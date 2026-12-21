use axum::{Json, Router, extract::State, routing::post};

use crate::{
    errors::AppResult,
    middleware::auth::AuthUser,
    services::voice_service::{self, VoiceSession},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new().route("/session", post(create_session))
}

async fn create_session(State(s): State<AppState>, user: AuthUser) -> AppResult<Json<VoiceSession>> {
    Ok(Json(voice_service::create_session(&s, user.id).await?))
}
