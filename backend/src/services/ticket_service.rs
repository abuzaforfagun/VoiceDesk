use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppResult;

#[derive(Serialize, sqlx::FromRow)]
pub struct Ticket {
    pub ticket_number: String,
    pub subject: String,
    pub description: String,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn create(
    db: &PgPool,
    user_id: Uuid,
    conversation_id: Option<Uuid>,
    subject: &str,
    description: &str,
) -> AppResult<Ticket> {
    // Idempotent per conversation: the agent retrying the same call must not duplicate tickets.
    if let Some(cid) = conversation_id {
        let existing: Option<Ticket> = sqlx::query_as(
            "SELECT ticket_number, subject, description, status, created_at FROM support_tickets
             WHERE user_id = $1 AND conversation_id = $2 AND subject = $3 AND description = $4",
        )
        .bind(user_id)
        .bind(cid)
        .bind(subject)
        .bind(description)
        .fetch_optional(db)
        .await?;
        if let Some(t) = existing {
            return Ok(t);
        }
    }
    Ok(sqlx::query_as(
        "INSERT INTO support_tickets (user_id, conversation_id, ticket_number, subject, description)
         VALUES ($1, $2, 'VD-' || nextval('ticket_number_seq'), $3, $4)
         RETURNING ticket_number, subject, description, status, created_at",
    )
    .bind(user_id)
    .bind(conversation_id)
    .bind(subject)
    .bind(description)
    .fetch_one(db)
    .await?)
}

pub async fn by_number(db: &PgPool, user_id: Uuid, number: &str) -> AppResult<Option<Ticket>> {
    Ok(sqlx::query_as(
        "SELECT ticket_number, subject, description, status, created_at FROM support_tickets
         WHERE user_id = $1 AND upper(ticket_number) = upper($2)",
    )
    .bind(user_id)
    .bind(number)
    .fetch_optional(db)
    .await?)
}
