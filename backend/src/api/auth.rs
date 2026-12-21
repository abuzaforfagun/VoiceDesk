use axum::{Json, Router, extract::State, middleware, routing::post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    errors::AppResult,
    middleware::rate_limit::limit_auth,
    services::auth_service::{self, RegisterInput},
    state::AppState,
};

#[derive(Deserialize)]
struct RegisterBody {
    name: String,
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginBody {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct TokenResponse {
    token: String,
    user_id: Uuid,
}

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .layer(middleware::from_fn_with_state(state, limit_auth))
}

async fn register(State(s): State<AppState>, Json(b): Json<RegisterBody>) -> AppResult<Json<TokenResponse>> {
    let user_id = auth_service::register(
        &s.db,
        &s.config,
        RegisterInput { name: b.name, email: b.email, password: b.password },
    )
    .await?;
    let token = auth_service::issue_token(&s.config.jwt_secret, s.config.jwt_ttl_hours, user_id)?;
    Ok(Json(TokenResponse { token, user_id }))
}

async fn login(State(s): State<AppState>, Json(b): Json<LoginBody>) -> AppResult<Json<TokenResponse>> {
    let user_id = auth_service::login(&s.db, &b.email, &b.password).await?;
    let token = auth_service::issue_token(&s.config.jwt_secret, s.config.jwt_ttl_hours, user_id)?;
    Ok(Json(TokenResponse { token, user_id }))
}
