use axum::{Json, Router, body::Bytes, extract::State, http::HeaderMap, routing::post};
use serde_json::{Value, json};

use crate::{
    errors::{AppError, AppResult},
    integrations::elevenlabs::webhook::verify_webhook_signature,
    services::conversation_service,
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new().route("/elevenlabs", post(elevenlabs))
}

async fn elevenlabs(State(s): State<AppState>, headers: HeaderMap, body: Bytes) -> AppResult<Json<Value>> {
    let secret = &s.config.elevenlabs_webhook_secret;
    if secret.is_empty() {
        return Err(AppError::NotConfigured("ElevenLabs webhook secret"));
    }
    let sig = headers
        .get("elevenlabs-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    if !verify_webhook_signature(secret, sig, &body, chrono::Utc::now().timestamp()) {
        return Err(AppError::Unauthorized);
    }
    let event: Value =
        serde_json::from_slice(&body).map_err(|_| AppError::BadRequest("invalid JSON".into()))?;
    conversation_service::ingest_post_call(&s.db, &event).await?;
    Ok(Json(json!({ "success": true })))
}
