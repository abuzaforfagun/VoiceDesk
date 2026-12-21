use serde::Serialize;
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    integrations::elevenlabs::client,
    state::AppState,
};

#[derive(Serialize)]
pub struct VoiceSession {
    pub conversation_id: Uuid,
    pub signed_url: String,
    /// Passed to the agent as dynamic variables; webhook tools echo `voicedesk_session_id` back.
    pub dynamic_variables: serde_json::Value,
}

pub async fn create_session(state: &AppState, user_id: Uuid) -> AppResult<VoiceSession> {
    let cfg = &state.config;
    if cfg.elevenlabs_api_key.is_empty() || cfg.elevenlabs_agent_id.is_empty() {
        return Err(AppError::NotConfigured("ElevenLabs"));
    }
    let name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::Unauthorized)?;
    let conversation_id: Uuid =
        sqlx::query_scalar("INSERT INTO conversations (user_id) VALUES ($1) RETURNING id")
            .bind(user_id)
            .fetch_one(&state.db)
            .await?;
    let signed_url =
        match client::get_signed_url(&state.http, &cfg.elevenlabs_api_key, &cfg.elevenlabs_agent_id).await {
            Ok(url) => url,
            Err(e) => {
                crate::services::conversation_service::mark_failed(&state.db, user_id, conversation_id).await?;
                return Err(e);
            }
        };
    Ok(VoiceSession {
        conversation_id,
        signed_url,
        dynamic_variables: serde_json::json!({
            "voicedesk_session_id": conversation_id,
            "customer_name": name,
        }),
    })
}
