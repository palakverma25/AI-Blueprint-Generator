use std::convert::TryFrom;

use serde_json::Value;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{BlueprintRow, ProjectResponse, ProjectRow, ProjectStatus};

#[derive(Debug, Clone, Copy)]
pub enum BlueprintSection {
    Features,
    Architecture,
    DbSchema,
    Apis,
    Frontend,
}

impl TryFrom<&str> for BlueprintSection {
    type Error = ();

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "features" => Ok(Self::Features),
            "architecture" => Ok(Self::Architecture),
            "db_schema" => Ok(Self::DbSchema),
            "apis" => Ok(Self::Apis),
            "frontend" => Ok(Self::Frontend),
            _ => Err(()),
        }
    }
}

pub async fn create_project(pool: &PgPool, prompt: &str) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO projects (prompt, status)
        VALUES ($1, 'pending')
        RETURNING id
        "#,
    )
    .bind(prompt)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO blueprint_outputs (project_id)
        VALUES ($1)
        "#,
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(id)
}

pub async fn set_project_status(
    pool: &PgPool,
    id: Uuid,
    status: ProjectStatus,
    error_message: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        UPDATE projects
        SET status = $1, error_message = $2, updated_at = NOW()
        WHERE id = $3
        "#,
    )
    .bind(status)
    .bind(error_message)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_project(pool: &PgPool, id: Uuid) -> Result<Option<ProjectResponse>, AppError> {
    let row: Option<ProjectRow> = sqlx::query_as(
        r#"
        SELECT id, prompt, status, error_message, created_at, updated_at
        FROM projects
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let Some(project) = row else {
        return Ok(None);
    };

    let bp: Option<BlueprintRow> = sqlx::query_as(
        r#"
        SELECT project_id, features, architecture, db_schema, apis, frontend, updated_at
        FROM blueprint_outputs
        WHERE project_id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let bp = bp.unwrap_or(BlueprintRow {
        project_id: id,
        features: None,
        architecture: None,
        db_schema: None,
        apis: None,
        frontend: None,
        updated_at: project.updated_at,
    });

    Ok(Some(ProjectResponse {
        id: project.id,
        prompt: project.prompt,
        status: project.status,
        error: project.error_message,
        features: bp.features.map(|j| j.0),
        architecture: bp.architecture.map(|j| j.0),
        db_schema: bp.db_schema.map(|j| j.0),
        apis: bp.apis.map(|j| j.0),
        frontend: bp.frontend.map(|j| j.0),
        created_at: project.created_at,
        updated_at: project.updated_at,
    }))
}

pub async fn update_blueprint_section(
    pool: &PgPool,
    project_id: Uuid,
    section: BlueprintSection,
    value: &Value,
) -> Result<(), AppError> {
    match section {
        BlueprintSection::Features => {
            sqlx::query(
                "UPDATE blueprint_outputs SET features = $1, updated_at = NOW() WHERE project_id = $2",
            )
            .bind(Json(value.clone()))
            .bind(project_id)
            .execute(pool)
            .await?;
        }
        BlueprintSection::Architecture => {
            sqlx::query(
                "UPDATE blueprint_outputs SET architecture = $1, updated_at = NOW() WHERE project_id = $2",
            )
            .bind(Json(value.clone()))
            .bind(project_id)
            .execute(pool)
            .await?;
        }
        BlueprintSection::DbSchema => {
            sqlx::query(
                "UPDATE blueprint_outputs SET db_schema = $1, updated_at = NOW() WHERE project_id = $2",
            )
            .bind(Json(value.clone()))
            .bind(project_id)
            .execute(pool)
            .await?;
        }
        BlueprintSection::Apis => {
            sqlx::query(
                "UPDATE blueprint_outputs SET apis = $1, updated_at = NOW() WHERE project_id = $2",
            )
            .bind(Json(value.clone()))
            .bind(project_id)
            .execute(pool)
            .await?;
        }
        BlueprintSection::Frontend => {
            sqlx::query(
                "UPDATE blueprint_outputs SET frontend = $1, updated_at = NOW() WHERE project_id = $2",
            )
            .bind(Json(value.clone()))
            .bind(project_id)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

pub async fn load_blueprint_row(pool: &PgPool, project_id: Uuid) -> Result<Option<BlueprintRow>, AppError> {
    let row: Option<BlueprintRow> = sqlx::query_as(
        r#"
        SELECT project_id, features, architecture, db_schema, apis, frontend, updated_at
        FROM blueprint_outputs
        WHERE project_id = $1
        "#,
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}
