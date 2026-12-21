use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

use crate::{errors::AppResult, middleware::auth::AuthUser, state::AppState};

#[derive(Serialize)]
struct TopQuestion {
    question: String,
    count: i64,
}

#[derive(Serialize)]
struct Overview {
    total_conversations: i64,
    failed_conversations: i64,
    avg_duration_secs: Option<f64>,
    avg_latency_ms: Option<f64>,
    tool_executions: i64,
    tool_success_rate: Option<f64>,
    avg_satisfaction: Option<f64>,
    top_questions: Vec<TopQuestion>,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/overview", get(overview))
}

async fn overview(State(s): State<AppState>, user: AuthUser) -> AppResult<Json<Overview>> {
    let (total, failed, avg_duration, avg_latency, avg_rating): (i64, i64, Option<f64>, Option<f64>, Option<f64>) =
        sqlx::query_as(
            "SELECT count(*), count(*) FILTER (WHERE status = 'failed'),
                    avg(duration_secs)::float8, avg(avg_latency_ms)::float8, avg(feedback_rating)::float8
             FROM conversations WHERE user_id = $1",
        )
        .bind(user.id)
        .fetch_one(&s.db)
        .await?;
    let (tools, ok): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE t.status = 'success')
         FROM tool_executions t JOIN conversations c ON c.id = t.conversation_id WHERE c.user_id = $1",
    )
    .bind(user.id)
    .fetch_one(&s.db)
    .await?;
    let questions: Vec<(String, i64)> = sqlx::query_as(
        "SELECT lower(content), count(*) FROM (
             SELECT DISTINCT ON (m.conversation_id) m.content
             FROM messages m JOIN conversations c ON c.id = m.conversation_id
             WHERE c.user_id = $1 AND m.role = 'user'
             ORDER BY m.conversation_id, m.position
         ) first_messages
         GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 5",
    )
    .bind(user.id)
    .fetch_all(&s.db)
    .await?;
    Ok(Json(Overview {
        total_conversations: total,
        failed_conversations: failed,
        avg_duration_secs: avg_duration,
        avg_latency_ms: avg_latency,
        tool_executions: tools,
        tool_success_rate: (tools > 0).then(|| ok as f64 / tools as f64),
        avg_satisfaction: avg_rating,
        top_questions: questions.into_iter().map(|(question, count)| TopQuestion { question, count }).collect(),
    }))
}
