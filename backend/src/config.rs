use anyhow::{Context, Result};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub frontend_origin: String,
    pub elevenlabs_api_key: String,
    pub elevenlabs_agent_id: String,
    pub agent_tool_secret: String,
    pub elevenlabs_webhook_secret: String,
    pub seed_demo_orders: bool,
}

fn var(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("missing env var {name}"))
}

fn opt(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let jwt_secret = var("JWT_SECRET")?;
        anyhow::ensure!(jwt_secret.len() >= 16, "JWT_SECRET must be at least 16 chars");
        Ok(Self {
            database_url: var("DATABASE_URL")?,
            bind_addr: std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()),
            jwt_secret,
            jwt_ttl_hours: opt("JWT_TTL_HOURS").parse().unwrap_or(24),
            frontend_origin: std::env::var("FRONTEND_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".into()),
            elevenlabs_api_key: opt("ELEVENLABS_API_KEY"),
            elevenlabs_agent_id: opt("ELEVENLABS_AGENT_ID"),
            agent_tool_secret: var("AGENT_TOOL_SECRET")?,
            elevenlabs_webhook_secret: opt("ELEVENLABS_WEBHOOK_SECRET"),
            seed_demo_orders: opt("SEED_DEMO_ORDERS") == "true",
        })
    }
}
