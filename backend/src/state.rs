use std::sync::Arc;

use sqlx::PgPool;

use crate::{config::Config, middleware::rate_limit::RateLimiter};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub http: reqwest::Client,
    pub auth_limiter: Arc<RateLimiter>,
}
