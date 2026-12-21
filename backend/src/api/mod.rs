pub mod analytics;
pub mod auth;
pub mod conversations;
pub mod users;
pub mod voice;
pub mod webhooks;

use axum::{Router, routing::post};

use crate::{agent_tools, state::AppState};

pub fn router(state: AppState) -> Router<AppState> {
    // Agent tools and webhooks are authenticated by shared secret / HMAC, not by user JWT.
    let tools = Router::new()
        .route("/get-customer-profile", post(agent_tools::orders::get_customer_profile))
        .route("/get-latest-order", post(agent_tools::orders::get_latest_order))
        .route("/get-order-status", post(agent_tools::orders::get_order_status))
        .route("/list-recent-orders", post(agent_tools::orders::list_recent_orders))
        .route("/create-ticket", post(agent_tools::tickets::create_support_ticket))
        .route("/get-ticket", post(agent_tools::tickets::get_support_ticket));

    Router::new()
        .nest("/auth", auth::routes(state))
        .nest("/users", users::routes())
        .nest("/voice", voice::routes())
        .nest("/conversations", conversations::routes())
        .nest("/analytics", analytics::routes())
        .nest("/agent/tools", tools)
        .nest("/webhooks", webhooks::routes())
}
