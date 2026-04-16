use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "project_status", rename_all = "lowercase")]
pub enum ProjectStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProjectBody {
    pub prompt: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectResponse {
    pub id: Uuid,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateJobResponse {
    pub job_id: Uuid,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponse {
    pub id: Uuid,
    pub prompt: String,
    pub status: ProjectStatus,
    pub error: Option<String>,
    pub features: Option<Value>,
    pub architecture: Option<Value>,
    pub db_schema: Option<Value>,
    pub apis: Option<Value>,
    pub frontend: Option<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub prompt: String,
    pub status: ProjectStatus,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct BlueprintRow {
    pub project_id: Uuid,
    pub features: Option<Json<Value>>,
    pub architecture: Option<Json<Value>>,
    pub db_schema: Option<Json<Value>>,
    pub apis: Option<Json<Value>>,
    pub frontend: Option<Json<Value>>,
    pub updated_at: DateTime<Utc>,
}
