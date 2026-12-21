use serde::Deserialize;

use crate::errors::{AppError, AppResult};

const BASE_URL: &str = "https://api.elevenlabs.io";

#[derive(Deserialize)]
struct SignedUrlResponse {
    signed_url: String,
}

/// Request a short-lived signed WebSocket URL so the browser never sees the API key.
pub async fn get_signed_url(http: &reqwest::Client, api_key: &str, agent_id: &str) -> AppResult<String> {
    let res = http
        .get(format!("{BASE_URL}/v1/convai/conversation/get-signed-url"))
        .query(&[("agent_id", agent_id)])
        .header("xi-api-key", api_key)
        .send()
        .await
        .map_err(|e| AppError::Upstream(format!("elevenlabs request failed: {e}")))?;
    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        return Err(AppError::Upstream(format!("elevenlabs returned {status}: {body}")));
    }
    let parsed: SignedUrlResponse = res
        .json()
        .await
        .map_err(|e| AppError::Upstream(format!("invalid elevenlabs response: {e}")))?;
    Ok(parsed.signed_url)
}
