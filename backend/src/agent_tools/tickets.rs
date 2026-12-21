use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{ToolContextIn, authorize, internal, respond};
use crate::{errors::AppResult, services::ticket_service, state::AppState};

#[derive(Deserialize)]
pub struct CreateTicketArgs {
    #[serde(flatten)]
    ctx: ToolContextIn,
    subject: String,
    description: String,
    /// The agent must set this to true only after the customer verbally confirmed.
    confirmed: bool,
}

pub async fn create_support_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateTicketArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let subject = req.subject.trim();
    let description = req.description.trim();
    let args = json!({ "subject": subject, "description": description, "confirmed": req.confirmed });
    let outcome = if !req.confirmed {
        Err("Not created. Read the ticket details back to the customer and get their confirmation first.".into())
    } else if subject.is_empty() || subject.len() > 200 {
        Err("The subject must be between 1 and 200 characters.".to_string())
    } else if description.is_empty() || description.len() > 2000 {
        Err("The description must be between 1 and 2000 characters.".to_string())
    } else {
        match ticket_service::create(&state.db, ctx.user_id, Some(ctx.conversation_id), subject, description).await
        {
            Ok(t) => Ok(json!({ "ticket": t })),
            Err(e) => Err(internal(e)),
        }
    };
    respond(&state, &ctx, "create_support_ticket", args, outcome).await
}

#[derive(Deserialize)]
pub struct GetTicketArgs {
    #[serde(flatten)]
    ctx: ToolContextIn,
    ticket_number: String,
}

pub async fn get_support_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<GetTicketArgs>,
) -> AppResult<Json<Value>> {
    let ctx = authorize(&state, &headers, &req.ctx).await?;
    let args = json!({ "ticket_number": req.ticket_number });
    let outcome = if !super::valid_reference(&req.ticket_number) {
        Err("That ticket number looks invalid.".to_string())
    } else {
        match ticket_service::by_number(&state.db, ctx.user_id, &req.ticket_number).await {
            Ok(Some(t)) => Ok(json!({ "ticket": t })),
            Ok(None) => Err("No ticket with that number was found for this customer.".to_string()),
            Err(e) => Err(internal(e)),
        }
    };
    respond(&state, &ctx, "get_support_ticket", args, outcome).await
}
