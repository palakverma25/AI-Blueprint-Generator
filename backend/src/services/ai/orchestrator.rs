use serde_json::{json, Value};
use uuid::Uuid;

use crate::models::ProjectStatus;
use crate::services::ai::client::{chat_completion, LlmError};
use crate::services::ai::parser::{parse_json_value, ParseError};
use crate::services::ai::prompts::PromptStep;
use crate::services::project_service::{
    self, BlueprintSection, load_blueprint_row,
};
use crate::state::AppState;

#[derive(Debug, thiserror::Error)]
pub enum OrchestratorError {
    #[error("llm: {0}")]
    Llm(#[from] LlmError),
    #[error("parse: {0}")]
    Parse(String),
    #[error("missing API key")]
    MissingApiKey,
}

fn map_parse(e: ParseError) -> OrchestratorError {
    OrchestratorError::Parse(e.to_string())
}

async fn call_and_parse_json(
    state: &AppState,
    system: &str,
    user: &str,
) -> Result<Value, OrchestratorError> {
    if state.config.openai_api_key.is_empty() {
        return Err(OrchestratorError::MissingApiKey);
    }

    let mut raw = chat_completion(
        &state.http,
        &state.config.openai_base_url,
        &state.config.openai_api_key,
        &state.config.openai_model,
        system,
        user,
    )
    .await?;

    match parse_json_value(&raw) {
        Ok(v) => Ok(v),
        Err(err) => {
            tracing::warn!(error = %err, "first JSON parse failed, retrying with repair prompt");
            let fix_user = format!(
                "Convert the following into a single valid JSON value. No markdown. No code fences.\n\n{raw}"
            );
            raw = chat_completion(
                &state.http,
                &state.config.openai_base_url,
                &state.config.openai_api_key,
                &state.config.openai_model,
                "You output only valid JSON.",
                &fix_user,
            )
            .await?;
            parse_json_value(&raw).map_err(map_parse)
        }
    }
}

pub async fn run_full_pipeline(state: AppState, project_id: Uuid, prompt: String) {
    let pool = state.pool.clone();

    if let Err(e) =
        project_service::set_project_status(&pool, project_id, ProjectStatus::Running, None).await
    {
        tracing::error!(%project_id, error = %e, "failed to set running");
        return;
    }

    let result = async {
        let mut prior = json!({ "product_prompt": prompt });

        let steps = [
            (PromptStep::Features, BlueprintSection::Features),
            (PromptStep::Architecture, BlueprintSection::Architecture),
            (PromptStep::DbSchema, BlueprintSection::DbSchema),
            (PromptStep::Apis, BlueprintSection::Apis),
            (PromptStep::Frontend, BlueprintSection::Frontend),
        ];

        for (step, section) in steps {
            let system = step.system_prompt();
            let user = step.user_prompt(&prompt, &prior.to_string());
            let value = call_and_parse_json(&state, system, &user).await?;
            project_service::update_blueprint_section(&pool, project_id, section, &value)
                .await
                .map_err(|e| OrchestratorError::Parse(e.to_string()))?;
            prior = value;
        }

        Ok::<(), OrchestratorError>(())
    }
    .await;

    match result {
        Ok(()) => {
            if let Err(e) =
                project_service::set_project_status(&pool, project_id, ProjectStatus::Completed, None).await
            {
                tracing::error!(%project_id, error = %e, "failed to mark completed");
            }
        }
        Err(e) => {
            tracing::error!(%project_id, error = %e, "pipeline failed");
            let msg = e.to_string();
            if let Err(db_err) = project_service::set_project_status(
                &pool,
                project_id,
                ProjectStatus::Failed,
                Some(&msg),
            )
            .await
            {
                tracing::error!(%project_id, error = %db_err, "failed to persist failure");
            }
        }
    }
}

pub async fn regenerate_section(state: AppState, project_id: Uuid, prompt: String, section: BlueprintSection) {
    let pool = state.pool.clone();

    if let Err(e) =
        project_service::set_project_status(&pool, project_id, ProjectStatus::Running, None).await
    {
        tracing::error!(%project_id, error = %e, "failed to set running");
        return;
    }

    let result = async {
        let bp = load_blueprint_row(&pool, project_id)
            .await
            .map_err(|e| OrchestratorError::Parse(e.to_string()))?
            .ok_or_else(|| OrchestratorError::Parse("missing blueprint row".into()))?;

        let prior_str = match section {
            BlueprintSection::Features => "{}".to_string(),
            BlueprintSection::Architecture => serde_json::to_string(&bp.features).unwrap_or_else(|_| "null".into()),
            BlueprintSection::DbSchema => {
                serde_json::to_string(&bp.architecture).unwrap_or_else(|_| "null".into())
            }
            BlueprintSection::Apis => serde_json::to_string(&bp.db_schema).unwrap_or_else(|_| "null".into()),
            BlueprintSection::Frontend => serde_json::to_string(&bp.apis).unwrap_or_else(|_| "null".into()),
        };

        let step = match section {
            BlueprintSection::Features => PromptStep::Features,
            BlueprintSection::Architecture => PromptStep::Architecture,
            BlueprintSection::DbSchema => PromptStep::DbSchema,
            BlueprintSection::Apis => PromptStep::Apis,
            BlueprintSection::Frontend => PromptStep::Frontend,
        };

        let system = step.system_prompt();
        let user = step.user_prompt(&prompt, &prior_str);
        let value = call_and_parse_json(&state, system, &user).await?;
        project_service::update_blueprint_section(&pool, project_id, section, &value)
            .await
            .map_err(|e| OrchestratorError::Parse(e.to_string()))?;
        Ok::<(), OrchestratorError>(())
    }
    .await;

    match result {
        Ok(()) => {
            if let Err(e) =
                project_service::set_project_status(&pool, project_id, ProjectStatus::Completed, None).await
            {
                tracing::error!(%project_id, error = %e, "failed to mark completed");
            }
        }
        Err(e) => {
            tracing::error!(%project_id, error = %e, "regenerate failed");
            let msg = e.to_string();
            if let Err(db_err) = project_service::set_project_status(
                &pool,
                project_id,
                ProjectStatus::Failed,
                Some(&msg),
            )
            .await
            {
                tracing::error!(%project_id, error = %db_err, "failed to persist failure");
            }
        }
    }
}
