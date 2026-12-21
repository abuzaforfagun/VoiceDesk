use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    errors::AppResult,
    middleware::auth::AuthUser,
    services::conversation_service::{self as svc, ConversationDetail, ConversationSummary, ListFilter},
    state::AppState,
};

#[derive(Deserialize)]
struct ListQuery {
    q: Option<String>,
    status: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct FeedbackBody {
    rating: i16,
    comment: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/{id}", get(detail))
        .route("/{id}/end", post(end))
        .route("/{id}/feedback", post(feedback))
}

async fn list(
    State(s): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<ConversationSummary>>> {
    let filter = ListFilter {
        q: q.q,
        status: q.status.filter(|s| !s.is_empty()),
        limit: q.limit.unwrap_or(20),
        offset: q.offset.unwrap_or(0),
    };
    Ok(Json(svc::list(&s.db, user.id, filter).await?))
}

async fn detail(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ConversationDetail>> {
    Ok(Json(svc::detail(&s.db, user.id, id).await?))
}

async fn end(State(s): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    svc::end(&s.db, user.id, id).await?;
    Ok(Json(json!({ "success": true })))
}

async fn feedback(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(b): Json<FeedbackBody>,
) -> AppResult<Json<Value>> {
    svc::set_feedback(&s.db, user.id, id, b.rating, b.comment).await?;
    Ok(Json(json!({ "success": true })))
}
