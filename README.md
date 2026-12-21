# VoiceDesk

AI voice support assistant ("Alex"): Rust (Axum, SQLx, PostgreSQL) backend, React + TypeScript frontend,
voice via ElevenLabs Agents (ElevenAgents). The browser talks to ElevenLabs directly; Rust handles auth,
signed-session creation, agent tools, webhooks and persistence. See `_plans/plan.md` for the full design.

## Run locally

```bash
cp .env.example .env          # then edit secrets
docker compose up -d db       # PostgreSQL
cd backend && cargo run       # applies migrations on start, listens on :8080
cd frontend && npm install && npm run dev   # http://localhost:5173 (proxies /api to :8080)
```

Tests: `cd backend && cargo test`. API spec: `GET /api/v1/openapi.json`.

With `SEED_DEMO_ORDERS=true`, every new user gets three demo orders so the agent has data to read.

## ElevenLabs setup (ElevenAgents)

1. Create an API key (needs ElevenAgents access) -> `ELEVENLABS_API_KEY`.
2. Create an agent named **Alex**; copy its ID -> `ELEVENLABS_AGENT_ID`. Use the system prompt from the plan,
   plus: "Before calling create_support_ticket, read the subject and description back and set `confirmed`
   to true only after the customer says yes."
3. In the agent's **Security** tab, enable authentication (signed URLs required).
4. Add **dynamic variable placeholders** `voicedesk_session_id` and `customer_name` (any default value).
   The backend fills them in per session.
5. Expose the backend publicly: `ngrok http 8080` -> `https://<id>.ngrok-free.app`.
6. Add one **webhook tool** per row. Every tool uses method `POST`, header `X-Tool-Secret: <AGENT_TOOL_SECRET>`
   (store it as an ElevenLabs secret) and these two body parameters, which must **not** be LLM-filled:

   | Body param | Value type | Value |
   |---|---|---|
   | `session_id` | Dynamic variable | `voicedesk_session_id` |
   | `conversation_id` | Dynamic variable | `system__conversation_id` |

   | Tool name | URL path (`/api/v1/agent/tools/...`) | Extra LLM-filled params |
   |---|---|---|
   | `get_customer_profile` | `get-customer-profile` | none |
   | `get_latest_order` | `get-latest-order` | none |
   | `get_order_status` | `get-order-status` | `order_number` (string) |
   | `list_recent_orders` | `list-recent-orders` | `limit` (integer, optional) |
   | `create_support_ticket` | `create-ticket` | `subject`, `description` (string), `confirmed` (boolean) |
   | `get_support_ticket` | `get-ticket` | `ticket_number` (string) |

7. Workspace settings -> Webhooks: add a **post-call transcription** webhook to
   `https://<id>.ngrok-free.app/api/v1/webhooks/elevenlabs`; copy its signing secret ->
   `ELEVENLABS_WEBHOOK_SECRET`.

## Security model

- The LLM never supplies a user ID. The tool endpoints receive a `session_id` that the backend minted for the
  logged-in user, and bind it to the ElevenLabs `conversation_id` on first use; a mismatched pair is rejected.
- Tool endpoints require the shared `X-Tool-Secret` (constant-time compare); sessions expire after 2 hours and
  only `connecting`/`active` sessions can call tools.
- Order and ticket queries always filter by the resolved `user_id`.
- `create_support_ticket` is refused unless `confirmed=true`, and is idempotent per conversation.
- Webhooks are HMAC-verified (30 min tolerance) and deduplicated through `webhook_events`.
- Login/register are rate limited per IP (20/min). Passwords use Argon2id.

## Known limits

- The transcript and summary in history appear only after ElevenLabs sends the post-call webhook.
- A dropped connection ends the session; the UI offers "Try again", which starts a new conversation.
- The "Processing" state is inferred (user spoke, agent has not replied yet); the SDK has no explicit event for it.
- Not yet implemented: `cancel_order_request` tool, user preferences UI.
