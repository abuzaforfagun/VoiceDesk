use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    state::AppState,
};

#[derive(Serialize, sqlx::FromRow)]
struct Profile {
    id: Uuid,
    name: String,
    email: String,
    language: String,
    preferences: Value,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
struct UpdateProfile {
    name: Option<String>,
    language: Option<String>,
    preferences: Option<Value>,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/me", get(me).patch(update_me))
}

async fn fetch(s: &AppState, id: Uuid) -> AppResult<Profile> {
    sqlx::query_as("SELECT id, name, email, language, preferences, created_at FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::Unauthorized)
}

async fn me(State(s): State<AppState>, user: AuthUser) -> AppResult<Json<Profile>> {
    Ok(Json(fetch(&s, user.id).await?))
}

async fn update_me(
    State(s): State<AppState>,
    user: AuthUser,
    Json(b): Json<UpdateProfile>,
) -> AppResult<Json<Profile>> {
    if let Some(n) = &b.name {
        if n.trim().is_empty() || n.len() > 100 {
            return Err(AppError::BadRequest("name must be 1-100 characters".into()));
        }
    }
    if let Some(l) = &b.language {
        if l.len() < 2 || l.len() > 10 || !l.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
            return Err(AppError::BadRequest("invalid language code".into()));
        }
    }
    if let Some(p) = &b.preferences {
        if !p.is_object() || p.to_string().len() > 4096 {
            return Err(AppError::BadRequest("preferences must be a small JSON object".into()));
        }
    }
    sqlx::query(
        "UPDATE users SET name = COALESCE($2, name), language = COALESCE($3, language),
                preferences = COALESCE($4, preferences) WHERE id = $1",
    )
    .bind(user.id)
    .bind(b.name.map(|n| n.trim().to_string()))
    .bind(b.language)
    .bind(b.preferences)
    .execute(&s.db)
    .await?;
    Ok(Json(fetch(&s, user.id).await?))
}
