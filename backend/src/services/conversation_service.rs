use serde::Serialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};

#[derive(Serialize, sqlx::FromRow)]
pub struct ConversationSummary {
    pub id: Uuid,
    pub status: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_secs: Option<i32>,
    pub summary: Option<String>,
    pub feedback_rating: Option<i16>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub time_in_call_secs: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ToolExecution {
    pub tool_name: String,
    pub arguments: Value,
    pub result: Option<Value>,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ConversationRecord {
    pub id: Uuid,
    pub elevenlabs_conversation_id: Option<String>,
    pub status: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_secs: Option<i32>,
    pub avg_latency_ms: Option<i32>,
    pub summary: Option<String>,
    pub feedback_rating: Option<i16>,
    pub feedback_comment: Option<String>,
}

#[derive(Serialize)]
pub struct ConversationDetail {
    #[serde(flatten)]
    pub conversation: ConversationRecord,
    pub messages: Vec<Message>,
    pub tool_executions: Vec<ToolExecution>,
}

pub struct ListFilter {
    pub q: Option<String>,
    pub status: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, user_id: Uuid, f: ListFilter) -> AppResult<Vec<ConversationSummary>> {
    let pattern = f.q.filter(|q| !q.trim().is_empty()).map(|q| {
        let escaped = q.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        format!("%{escaped}%")
    });
    Ok(sqlx::query_as(
        "SELECT c.id, c.status, c.started_at, c.ended_at, c.duration_secs, c.summary, c.feedback_rating
         FROM conversations c
         WHERE c.user_id = $1
           AND ($2::text IS NULL OR c.status = $2)
           AND ($3::text IS NULL OR c.summary ILIKE $3 OR EXISTS (
                SELECT 1 FROM messages m WHERE m.conversation_id = c.id AND m.content ILIKE $3))
         ORDER BY c.started_at DESC
         LIMIT $4 OFFSET $5",
    )
    .bind(user_id)
    .bind(f.status)
    .bind(pattern)
    .bind(f.limit.clamp(1, 100))
    .bind(f.offset.max(0))
    .fetch_all(db)
    .await?)
}

pub async fn detail(db: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<ConversationDetail> {
    let conversation: ConversationRecord = sqlx::query_as(
        "SELECT id, elevenlabs_conversation_id, status, started_at, ended_at, duration_secs,
                avg_latency_ms, summary, feedback_rating, feedback_comment
         FROM conversations WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or(AppError::NotFound)?;
    let messages = sqlx::query_as(
        "SELECT role, content, time_in_call_secs, created_at FROM messages
         WHERE conversation_id = $1 ORDER BY position",
    )
    .bind(id)
    .fetch_all(db)
    .await?;
    let tool_executions = sqlx::query_as(
        "SELECT tool_name, arguments, result, status, created_at FROM tool_executions
         WHERE conversation_id = $1 ORDER BY created_at",
    )
    .bind(id)
    .fetch_all(db)
    .await?;
    Ok(ConversationDetail { conversation, messages, tool_executions })
}

pub async fn end(db: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let res = sqlx::query(
        "UPDATE conversations SET
            status = CASE WHEN status IN ('connecting','active') THEN 'completed' ELSE status END,
            ended_at = COALESCE(ended_at, now()),
            duration_secs = COALESCE(duration_secs, EXTRACT(EPOCH FROM (now() - started_at))::int)
         WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .execute(db)
    .await?;
    if res.rows_affected() == 0 { Err(AppError::NotFound) } else { Ok(()) }
}

pub async fn mark_failed(db: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE conversations SET status = 'failed', ended_at = COALESCE(ended_at, now())
         WHERE id = $1 AND user_id = $2 AND status IN ('connecting','active')",
    )
    .bind(id)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_feedback(
    db: &PgPool,
    user_id: Uuid,
    id: Uuid,
    rating: i16,
    comment: Option<String>,
) -> AppResult<()> {
    if !(1..=5).contains(&rating) {
        return Err(AppError::BadRequest("rating must be between 1 and 5".into()));
    }
    let comment = comment.map(|c| c.chars().take(1000).collect::<String>());
    let res = sqlx::query(
        "UPDATE conversations SET feedback_rating = $3, feedback_comment = $4 WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .bind(rating)
    .bind(comment)
    .execute(db)
    .await?;
    if res.rows_affected() == 0 { Err(AppError::NotFound) } else { Ok(()) }
}

/// Persist an ElevenLabs post-call transcription payload. Safe to call repeatedly.
pub async fn ingest_post_call(db: &PgPool, event: &Value) -> AppResult<()> {
    let data = &event["data"];
    let el_id = data["conversation_id"].as_str().unwrap_or_default();
    let event_type = event["type"].as_str().unwrap_or("unknown");
    if el_id.is_empty() {
        return Err(AppError::BadRequest("missing conversation_id".into()));
    }

    let mut tx = db.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO webhook_events (event_key, event_type) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(format!("{event_type}:{el_id}"))
    .bind(event_type)
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        tracing::info!("duplicate webhook event {event_type}:{el_id}, ignoring");
        return Ok(());
    }
    if event_type != "post_call_transcription" {
        tx.commit().await?;
        return Ok(());
    }

    let session = data["conversation_initiation_client_data"]["dynamic_variables"]["voicedesk_session_id"]
        .as_str()
        .and_then(|s| Uuid::parse_str(s).ok());
    let conv: Option<(Uuid, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT id, started_at FROM conversations WHERE id = $1 OR elevenlabs_conversation_id = $2 LIMIT 1",
    )
    .bind(session)
    .bind(el_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((conv_id, started_at)) = conv else {
        tracing::warn!("post-call webhook for unknown conversation {el_id}");
        tx.commit().await?;
        return Ok(());
    };

    let transcript = data["transcript"].as_array().cloned().unwrap_or_default();
    let duration = data["metadata"]["call_duration_secs"].as_i64().map(|d| d as i32);
    let failed = data["status"].as_str() == Some("failed");

    // Average agent response latency, when ElevenLabs reports turn metrics.
    let latencies: Vec<f64> = transcript
        .iter()
        .filter_map(|t| {
            t["conversation_turn_metrics"]["metrics"]["convai_llm_service_ttfb"]["elapsed_time"].as_f64()
        })
        .collect();
    let avg_latency_ms = (!latencies.is_empty())
        .then(|| (latencies.iter().sum::<f64>() / latencies.len() as f64 * 1000.0) as i32);

    sqlx::query(
        "UPDATE conversations SET
            elevenlabs_conversation_id = COALESCE(elevenlabs_conversation_id, $2),
            status = $3,
            ended_at = $4 + make_interval(secs => COALESCE($5, 0)),
            duration_secs = $5, avg_latency_ms = $6, summary = $7
         WHERE id = $1",
    )
    .bind(conv_id)
    .bind(el_id)
    .bind(if failed { "failed" } else { "completed" })
    .bind(started_at)
    .bind(duration)
    .bind(avg_latency_ms)
    .bind(data["analysis"]["transcript_summary"].as_str())
    .execute(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM messages WHERE conversation_id = $1")
        .bind(conv_id)
        .execute(&mut *tx)
        .await?;
    let mut pos = 0;
    for turn in &transcript {
        let Some(content) = turn["message"].as_str().filter(|m| !m.trim().is_empty()) else {
            continue;
        };
        let role = if turn["role"].as_str() == Some("user") { "user" } else { "assistant" };
        sqlx::query(
            "INSERT INTO messages (conversation_id, role, content, position, time_in_call_secs)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(conv_id)
        .bind(role)
        .bind(content)
        .bind(pos)
        .bind(turn["time_in_call_secs"].as_i64().map(|t| t as i32))
        .execute(&mut *tx)
        .await?;
        pos += 1;
    }
    tx.commit().await?;
    Ok(())
}
