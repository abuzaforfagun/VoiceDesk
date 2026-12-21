use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppResult;

#[derive(Serialize, sqlx::FromRow)]
pub struct Order {
    pub order_number: String,
    pub status: String,
    pub estimated_delivery: Option<chrono::NaiveDate>,
    pub total_cents: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list_recent(db: &PgPool, user_id: Uuid, limit: i64) -> AppResult<Vec<Order>> {
    Ok(sqlx::query_as(
        "SELECT order_number, status, estimated_delivery, total_cents, created_at
         FROM orders WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(db)
    .await?)
}

pub async fn latest(db: &PgPool, user_id: Uuid) -> AppResult<Option<Order>> {
    Ok(list_recent(db, user_id, 1).await?.into_iter().next())
}

/// Ownership is enforced in the query: other users' orders are indistinguishable from missing ones.
pub async fn by_number(db: &PgPool, user_id: Uuid, number: &str) -> AppResult<Option<Order>> {
    Ok(sqlx::query_as(
        "SELECT order_number, status, estimated_delivery, total_cents, created_at
         FROM orders WHERE user_id = $1 AND upper(order_number) = upper($2)",
    )
    .bind(user_id)
    .bind(number)
    .fetch_optional(db)
    .await?)
}
pub async fn seed_demo_orders(db: &PgPool, user_id: Uuid) -> AppResult<()> {
    let demo = [
        ("shipped", 3, 4599, 1),
        ("processing", 6, 12999, 2),
        ("delivered", -4, 2450, 12),
    ];
    for (status, eta_days, total, age_days) in demo {
        let number = format!("ORD-{}", &Uuid::new_v4().simple().to_string()[..8].to_uppercase());
        sqlx::query(
            "INSERT INTO orders (user_id, order_number, status, estimated_delivery, total_cents, created_at)
             VALUES ($1, $2, $3, CURRENT_DATE + $4::int, $5, now() - make_interval(days => $6))",
        )
        .bind(user_id)
        .bind(number)
        .bind(status)
        .bind(eta_days)
        .bind(total)
        .bind(age_days)
        .execute(db)
        .await?;
    }
    Ok(())
}


