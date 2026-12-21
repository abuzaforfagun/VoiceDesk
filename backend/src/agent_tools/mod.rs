//! Webhook tools called by the ElevenLabs agent.
//!
//! Identity is never taken from the LLM. Each request carries `session_id` (a dynamic variable
//! set by our backend when the session was created) and the ElevenLabs `conversation_id`
//! (system variable). The session binds to exactly one ElevenLabs conversation on first use.

pub mod orders;
pub mod tickets;

use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    state::AppState,
};

const SESSION_MAX_AGE_HOURS: i64 = 2;

#[derive(Deserialize)]
pub struct ToolContextIn {
    pub session_id: Uuid,
    pub conversation_id: String,
}

pub struct ToolContext {
    pub user_id: Uuid,
    pub conversation_id: Uuid,
}

pub async fn authorize(state: &AppState, headers: &HeaderMap, input: &ToolContextIn) -> AppResult<ToolContext> {
    let provided = headers.get("x-tool-secret").and_then(|v| v.to_str().ok()).unwrap_or("");
    let expected = state.config.agent_tool_secret.as_bytes();
    if expected.is_empty() || provided.as_bytes().ct_eq(expected).unwrap_u8() != 1 {
        return Err(AppError::Unauthorized);
    }
    if input.conversation_id.is_empty() || input.conversation_id.len() > 128 {
        return Err(AppError::BadRequest("invalid conversation_id".into()));
    }
    let row: Option<(Uuid, Option<String>, String, chrono::DateTime<Utc>)> = sqlx::query_as(
        "SELECT user_id, elevenlabs_conversation_id, status, started_at FROM conversations WHERE id = $1",
    )
    .bind(input.session_id)
    .fetch_optional(&state.db)
    .await?;
    let (user_id, bound, status, started_at) = row.ok_or(AppError::Unauthorized)?;
    if !matches!(status.as_str(), "connecting" | "active")
        || started_at < Utc::now() - Duration::hours(SESSION_MAX_AGE_HOURS)
    {
        return Err(AppError::Unauthorized);
    }
    match bound {
        Some(b) if b != input.conversation_id => return Err(AppError::Unauthorized),
        Some(_) => {}
        None => {
            // Atomic first-use binding; losing a race to a different id fails closed.
            let res = sqlx::query(
                "UPDATE conversations SET elevenlabs_conversation_id = $2, status = 'active'
                 WHERE id = $1 AND elevenlabs_conversation_id IS NULL",
            )
            .bind(input.session_id)
            .bind(&input.conversation_id)
            .execute(&state.db)
            .await
            .map_err(|e| match e {
                sqlx::Error::Database(d) if d.is_unique_violation() => AppError::Unauthorized,
                other => other.into(),
            })?;
            if res.rows_affected() == 0 {
                return Err(AppError::Unauthorized);
            }
        }
    }
    Ok(ToolContext { user_id, conversation_id: input.session_id })
}

/// Record the execution and shape the JSON the agent receives. Business failures return
/// HTTP 200 with `success: false` so the agent can explain them to the customer.
pub async fn respond(
    state: &AppState,
    ctx: &ToolContext,
    tool: &str,
    arguments: Value,
    outcome: Result<Value, String>,
) -> AppResult<axum::Json<Value>> {
    let (status, body) = match outcome {
        Ok(mut v) => {
            v["success"] = json!(true);
            ("success", v)
        }
        Err(msg) => ("error", json!({ "success": false, "error": msg })),
    };
    sqlx::query(
        "INSERT INTO tool_executions (conversation_id, tool_name, arguments, result, status)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(ctx.conversation_id)
    .bind(tool)
    .bind(arguments)
    .bind(&body)
    .bind(status)
    .execute(&state.db)
    .await?;
    Ok(axum::Json(body))
}

pub fn internal(e: AppError) -> String {
    tracing::error!("tool failure: {e}");
    "A system error occurred while processing this request.".into()
}

/// Order and ticket references: short, alphanumeric with dashes.
pub fn valid_reference(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}
