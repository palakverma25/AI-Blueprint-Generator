use std::convert::TryFrom;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateProjectBody, CreateProjectResponse, GenerateJobResponse, ProjectResponse,
};
use crate::services::ai::{regenerate_section, run_full_pipeline};
use crate::services::project_service::{self, BlueprintSection};
use crate::state::AppState;

pub async fn create_project(
    State(state): State<AppState>,
    Json(body): Json<CreateProjectBody>,
) -> Result<Json<CreateProjectResponse>, AppError> {
    let prompt = body.prompt.trim().to_string();
    if prompt.is_empty() {
        return Err(AppError::BadRequest("prompt is required".into()));
    }
    let id = project_service::create_project(&state.pool, &prompt).await?;
    Ok(Json(CreateProjectResponse { id }))
}

pub async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ProjectResponse>, AppError> {
    let row = project_service::get_project(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(row))
}

pub async fn trigger_generate(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<GenerateJobResponse>), AppError> {
    let prompt: Option<String> = sqlx::query_scalar("SELECT prompt FROM projects WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let prompt = prompt.ok_or(AppError::NotFound)?;

    let bg = state.clone();
    tokio::spawn(async move {
        run_full_pipeline(bg, id, prompt).await;
    });

    Ok((StatusCode::ACCEPTED, Json(GenerateJobResponse { job_id: id })))
}

pub async fn trigger_regenerate(
    State(state): State<AppState>,
    Path((id, section)): Path<(Uuid, String)>,
) -> Result<(StatusCode, Json<GenerateJobResponse>), AppError> {
    let section = BlueprintSection::try_from(section.as_str())
        .map_err(|_| AppError::BadRequest("invalid section".into()))?;

    let prompt: Option<String> = sqlx::query_scalar("SELECT prompt FROM projects WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let prompt = prompt.ok_or(AppError::NotFound)?;

    let bg = state.clone();
    tokio::spawn(async move {
        regenerate_section(bg, id, prompt, section).await;
    });

    Ok((StatusCode::ACCEPTED, Json(GenerateJobResponse { job_id: id })))
}
