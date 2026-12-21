use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{ToolContextIn, authorize, internal, respond, valid_reference};
use crate::{errors::AppResult, services::order_service, state::AppState};

#[derive(Deserialize)]
pub struct NoArgs {
    #[serde(flatten)]
    ctx: ToolContextIn,
}

#[derive(Deserialize)]
pub struct OrderStatusArgs {
    #[serde(flatten)]
    ctx: ToolContextIn,
    order_number: String,
}

#[derive(Deserialize)]
pub struct ListArgs {
    #[serde(flatten)]
    ctx: ToolContextIn,
    limit: Option<i64>,
}

pub async fn get_customer_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<NoArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let row: Option<(String, String, String, chrono::DateTime<chrono::Utc>)> =
        sqlx::query_as("SELECT name, email, language, created_at FROM users WHERE id = $1")
            .bind(ctx.user_id)
            .fetch_optional(&state.db)
            .await?;
    let outcome = row
        .map(|(name, email, language, created)| {
            json!({ "customer": { "name": name, "email": email, "language": language,
                                  "member_since": created.date_naive() } })
        })
        .ok_or_else(|| "Customer not found.".to_string());
    respond(&state, &ctx, "get_customer_profile", json!({}), outcome).await
}

pub async fn get_latest_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<NoArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let outcome = match order_service::latest(&state.db, ctx.user_id).await {
        Ok(Some(o)) => Ok(json!({ "order": o })),
        Ok(None) => Err("The customer has no orders.".to_string()),
        Err(e) => Err(internal(e)),
    };
    respond(&state, &ctx, "get_latest_order", json!({}), outcome).await
}

pub async fn get_order_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<OrderStatusArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let args = json!({ "order_number": req.order_number });
    let outcome = if !valid_reference(&req.order_number) {
        Err("That order number looks invalid. Ask the customer to repeat it.".to_string())
    } else {
        match order_service::by_number(&state.db, ctx.user_id, &req.order_number).await {
            Ok(Some(o)) => Ok(json!({ "order": o })),
            Ok(None) => Err("No order with that number was found for this customer.".to_string()),
            Err(e) => Err(internal(e)),
        }
    };
    respond(&state, &ctx, "get_order_status", args, outcome).await
}

pub async fn list_recent_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ListArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let limit = req.limit.unwrap_or(5).clamp(1, 10);
    let outcome = match order_service::list_recent(&state.db, ctx.user_id, limit).await {
        Ok(orders) => Ok(json!({ "count": orders.len(), "orders": orders })),
        Err(e) => Err(internal(e)),
    };
    respond(&state, &ctx, "list_recent_orders", json!({ "limit": limit }), outcome).await
}
