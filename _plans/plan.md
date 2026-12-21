# VoiceDesk — Complete Project Plan

**Stack:** Rust + React + TypeScript + ElevenLabs + PostgreSQL  
**Project type:** AI-powered real-time voice assistant  
**Architecture:** Modular monolith  
**Target:** Full-stack MVP

---

# 1. Product Vision

VoiceDesk is an AI-powered voice customer support assistant that allows users to interact with an AI agent through natural conversations.

Users should be able to:
- Have real-time voice conversations.
- Ask questions naturally.
- Interrupt the assistant while it speaks.
- Retrieve customer and order information.
- Create support tickets.
- Ask contextual follow-up questions.
- Review previous conversations.
- View conversation analytics.

## Example Interaction

**User:** Hey, I need some help. Can you check my recent orders?

**Alex:** Sure! I found two recent orders. Would you like me to check the latest one?

**User:** Yes, and tell me when it will arrive.

**Alex:** Your latest order is currently being shipped and is expected to arrive on December 24th.

**User:** Can you create a support ticket?

**Alex:** Of course. What issue would you like me to include?

**User:** The delivery is taking too long.

**Alex:** I've created your support ticket. Your reference number is VD-1024.

---

# 2. Technology Stack

| Component | Technology | Responsibility |
|---|---|---|
| Frontend | React + TypeScript | UI and audio interaction |
| Backend | Rust + Axum | APIs and business logic |
| Async runtime | Tokio | Concurrent operations |
| Database | PostgreSQL | Persistent storage |
| Database client | SQLx | Queries and migrations |
| Voice engine | ElevenLabs Agents | Real-time voice |
| Authentication | JWT | User sessions |
| Realtime transport | WebRTC / WebSocket | Audio and events |
| Deployment | Docker | Containerization |
| API documentation | OpenAPI | Backend documentation |

Use a modular monolith initially. Avoid introducing microservices until there is a real need.

---

# 3. High-Level Architecture

```mermaid
flowchart TB
    U[User]

    subgraph Frontend
      R[React Application]
      A[Audio Interface]
      T[Conversation Transcript]
    end

    subgraph Voice
      E[ElevenLabs Voice Agent]
      L[LLM / Conversation Engine]
    end

    subgraph Backend
      API[Rust Axum API]
      AUTH[Authentication]
      TOOLS[Agent Tool Handlers]
      CHAT[Conversation Service]
    end

    DB[(PostgreSQL)]

    U --> R
    R --> A
    A <--> E
    E <--> L
    R --> API
    API --> AUTH
    API --> CHAT
    L --> TOOLS
    TOOLS --> API
    API --> DB
    CHAT --> DB
    E --> T
```

### Architectural principle

Let ElevenLabs manage real-time voice communication.

React connects directly to ElevenLabs using its supported client-side SDK.

Rust handles:
- Authentication.
- Session credential generation.
- Business logic.
- Database operations.
- Agent tool execution.
- Conversation persistence.
- Webhook processing.

Avoid proxying raw audio through Rust initially.

---

# 4. Product Modules

## 4.1 Voice Conversation Module

The most important module.

Features:
- Start and end voice sessions.
- Microphone permission handling.
- Live listening/speaking status.
- Audio waveform visualization.
- Live transcription.
- Interrupt assistant while speaking.
- Silence and timeout handling.
- Reconnection after network failures.
- Connection and error states.

Suggested conversation states:

```rust
pub enum ConversationState {
    Idle,
    Connecting,
    Listening,
    Processing,
    Speaking,
    Reconnecting,
    Completed,
    Failed,
}
```

The frontend should reflect actual session events rather than guessing the conversation state.

## 4.2 AI Assistant Module

Create one assistant named Alex.

### Personality

- Friendly and conversational.
- Concise responses.
- Natural speaking style.
- Asks clarification questions when necessary.
- Doesn't invent customer or order information.
- Confirms important actions before execution.

### Responsibilities

- Retrieve customer information.
- Check order status.
- List recent orders.
- Create support tickets.
- Answer support-related questions.

## 4.3 Agent Tools Module

The assistant should execute backend functions through ElevenLabs webhook tools.

| Tool | Description | Permission |
|---|---|---|
| `get_customer_profile` | Retrieve customer information | Read |
| `get_latest_order` | Retrieve latest order | Read |
| `get_order_status` | Check specific order | Read |
| `list_recent_orders` | List recent orders | Read |
| `create_support_ticket` | Create support ticket | Write |
| `get_support_ticket` | Retrieve ticket details | Read |
| `cancel_order_request` | Request order cancellation | Write |

Implement the first five for the initial MVP.

Security requirements:
- Derive customer identity from trusted server-side session context.
- Never trust user IDs supplied by the LLM.
- Validate every tool argument.
- Verify authorization before accessing customer data.
- Require confirmation for consequential actions.
- Never report success unless the backend confirms it.

## 4.4 Conversation Management

Every conversation should have a persistent record.

Features:
- Conversation list.
- Conversation details.
- Transcripts.
- Start and end timestamps.
- Duration.
- Conversation status.
- Tool execution history.
- User feedback.

## 4.5 User Management

Features:
- Registration and login.
- JWT authentication.
- User profiles.
- User-specific conversations.
- User preferences.
- Language preferences.

## 4.6 Analytics

Track:
- Total conversations.
- Average conversation duration.
- Average response latency.
- Tool execution success rate.
- Failed conversations.
- Frequently asked questions.
- User satisfaction.

---

# 5. ElevenLabs Integration

Use ElevenLabs Agents with the official React SDK.

Documentation:
- https://elevenlabs.io/docs/eleven-agents/overview
- https://elevenlabs.io/docs/eleven-agents/libraries/react
- https://elevenlabs.io/docs/eleven-agents/customization/authentication
- https://elevenlabs.io/docs/eleven-agents/customization/tools/webhook-tools
- https://elevenlabs.io/docs/eleven-agents/workflows/post-call-webhooks

## 5.1 Create an ElevenLabs Agent

Suggested configuration:

| Setting | Configuration |
|---|---|
| Agent name | Alex |
| Voice | Natural conversational voice |
| Language | English initially |
| Conversation mode | Voice |
| LLM | Supported conversational model |
| First message | Friendly greeting |
| Tools | Backend webhook tools |

## 5.2 Agent System Prompt

```text
# Identity

You are Alex, a friendly AI customer support
assistant for VoiceDesk.

# Personality

- Be natural, friendly and conversational.
- Speak clearly and use concise responses.
- Avoid unnecessary technical terminology.
- Ask clarification questions when information is missing.

# Responsibilities

- Help customers check their orders.
- Retrieve customer information.
- Create support tickets.
- Answer questions about order and support status.

# Tool Usage

- Use get_customer_profile when customer information is needed.
- Use get_latest_order when the user asks about their latest order.
- Use get_order_status when the user asks about a specific order.
- Use create_support_ticket when the user wants to report an issue.

# Security

- Never assume a customer ID supplied by the user is valid.
- Never disclose another customer's information.
- Never invent order information or ticket IDs.
- Confirm important actions before executing them.
- Never claim an action succeeded unless the backend confirms it.

# Conversation Behavior

- Maintain context throughout the conversation.
- Avoid asking for information already provided.
- If a request is unclear, ask one question at a time.
- If a tool fails, apologize and explain the failure.

# Closing

Before ending a conversation, ask whether the customer needs anything else.
```

## 5.3 React SDK Installation

```bash
npm install @elevenlabs/react
```

Create a frontend abstraction:

```typescript
interface VoiceSession {
  start(): Promise<void>;
  stop(): Promise<void>;
  getStatus(): string;
  getTranscript(): TranscriptMessage[];
}
```

Keep SDK-specific implementation inside a dedicated voice service.

## 5.4 Secure Session Initialization

Flow:

1. User logs into React.
2. React requests a voice session from Rust.
3. Rust validates the user's JWT.
4. Rust requests a signed URL from ElevenLabs using its secret API key.
5. Rust returns the temporary connection credential.
6. React connects to the ElevenLabs agent.

```text
React
  |
  | POST /api/v1/voice/session
  | Authorization: Bearer JWT
  v
Rust API
  |
  | Validate user
  | Request signed URL
  v
ElevenLabs API
  |
  | Temporary signed URL
  v
Rust API
  |
  | Return connection credential
  v
React
  |
  | Connect to voice agent
  v
ElevenLabs
```

Never expose the ElevenLabs API key in frontend code.

## 5.5 Backend Tool Integration

Example tool:

**Name:** `get_latest_order`

**Endpoint:**

```http
POST /api/v1/agent/tools/get-latest-order
```

Example request:

```json
{
  "conversation_id": "conv_123"
}
```

The Rust backend should resolve the authenticated user through trusted session context.

Example response:

```json
{
  "success": true,
  "order": {
    "order_number": "ORD-1024",
    "status": "shipped",
    "estimated_delivery": "2026-12-24"
  }
}
```

The agent uses the result to formulate a spoken response.

## 5.6 Post-Call Webhooks

Configure ElevenLabs post-call webhooks.

Receive:
- Conversation ID.
- Transcript.
- Conversation metadata.
- Analysis results, where configured.
- Extracted information.

Persist relevant information in PostgreSQL.

Implement webhook signature verification and idempotent event processing.

---

# 6. Rust Backend Architecture

Use:
- Axum.
- Tokio.
- SQLx.
- PostgreSQL.
- Serde.
- Reqwest.
- Tracing.

## 6.1 Project Structure

```text
voicedesk/
│
├── backend/
│   ├── Cargo.toml
│   ├── migrations/
│   │
│   └── src/
│       ├── main.rs
│       ├── config.rs
│       ├── state.rs
│       │
│       ├── api/
│       │   ├── mod.rs
│       │   ├── auth.rs
│       │   ├── users.rs
│       │   ├── conversations.rs
│       │   ├── voice.rs
│       │   ├── tickets.rs
│       │   └── webhooks.rs
│       │
│       ├── services/
│       │   ├── auth_service.rs
│       │   ├── voice_service.rs
│       │   ├── conversation_service.rs
│       │   ├── order_service.rs
│       │   └── ticket_service.rs
│       │
│       ├── integrations/
│       │   └── elevenlabs/
│       │       ├── client.rs
│       │       ├── models.rs
│       │       └── errors.rs
│       │
│       ├── agent_tools/
│       │   ├── mod.rs
│       │   ├── orders.rs
│       │   └── tickets.rs
│       │
│       ├── repositories/
│       │   ├── users.rs
│       │   ├── conversations.rs
│       │   ├── messages.rs
│       │   └── tickets.rs
│       │
│       ├── middleware/
│       │   ├── auth.rs
│       │   └── rate_limit.rs
│       │
│       └── errors.rs
│
├── frontend/
│   ├── src/
│   │   ├── components/
│   │   ├── features/
│   │   │   ├── voice/
│   │   │   ├── conversations/
│   │   │   ├── dashboard/
│   │   │   └── authentication/
│   │   ├── hooks/
│   │   ├── services/
│   │   ├── types/
│   │   └── App.tsx
│   └── package.json
│
├── docker-compose.yml
└── README.md
```

## 6.2 Suggested Cargo Dependencies

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

sqlx = { version = "0.8", features = [
  "runtime-tokio",
  "postgres",
  "uuid",
  "chrono",
  "macros"
]}

uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
reqwest = { version = "0.12", features = ["json"] }
thiserror = "2"
anyhow = "1"
tracing = "0.1"
```

Use compatible current releases when initializing the project.

## 6.3 API Endpoints

| Method | Endpoint | Purpose |
|---|---|---|
| POST | `/api/v1/auth/register` | Register |
| POST | `/api/v1/auth/login` | Login |
| GET | `/api/v1/users/me` | Current user |
| POST | `/api/v1/voice/session` | Generate session credential |
| GET | `/api/v1/conversations` | List conversations |
| GET | `/api/v1/conversations/:id` | Conversation details |
| POST | `/api/v1/agent/tools/get-latest-order` | Agent tool |
| POST | `/api/v1/agent/tools/get-order-status` | Agent tool |
| POST | `/api/v1/agent/tools/create-ticket` | Agent tool |
| POST | `/api/v1/webhooks/elevenlabs` | Post-call webhook |
| GET | `/api/v1/analytics/overview` | Analytics |

Keep webhook routes separate from normal user-facing APIs.

---

# 7. PostgreSQL Database Design

Start with six tables.

## 7.1 Entity Relationships

```mermaid
erDiagram
    users ||--o{ conversations : owns
    conversations ||--o{ messages : contains
    conversations ||--o{ tool_executions : invokes
    users ||--o{ orders : places
    users ||--o{ support_tickets : creates
    conversations ||--o{ support_tickets : generates

    users {
      uuid id PK
      string name
      string email
      string password_hash
      timestamp created_at
    }

    conversations {
      uuid id PK
      uuid user_id FK
      string elevenlabs_conversation_id
      string status
      timestamp started_at
      timestamp ended_at
    }

    messages {
      uuid id PK
      uuid conversation_id FK
      string role
      text content
      timestamp created_at
    }

    tool_executions {
      uuid id PK
      uuid conversation_id FK
      string tool_name
      jsonb arguments
      jsonb result
      string status
      timestamp created_at
    }

    orders {
      uuid id PK
      uuid user_id FK
      string order_number
      string status
      date estimated_delivery
    }

    support_tickets {
      uuid id PK
      uuid user_id FK
      uuid conversation_id FK
      string ticket_number
      string subject
      text description
      string status
    }
```

## 7.2 Database Considerations

- Use UUID primary keys.
- Index `user_id` and `conversation_id`.
- Use JSONB for tool arguments and results.
- Store ElevenLabs conversation IDs as external identifiers.
- Store timestamps in UTC.
- Enforce user ownership at the service/repository layer.
- Avoid storing secrets in conversation messages.
- Add a `webhook_events` table with a unique event identifier to prevent duplicate processing.

---

# 8. React Frontend

Build five screens.

## Screen 1: Login

- Email/password login.
- Registration.
- Authentication state.

## Screen 2: Voice Assistant

The primary application screen.

Components:
- Large microphone button.
- Live audio waveform.
- Listening/speaking indicator.
- Conversation transcript.
- End conversation button.
- Connection status.

## Screen 3: Conversation History

- Previous conversations.
- Duration.
- Date.
- Status.
- Search and filtering.

## Screen 4: Conversation Details

- Transcript.
- Tool execution history.
- Timestamps.
- Assistant responses.
- Conversation metadata.

## Screen 5: Analytics

- Total conversations.
- Average duration.
- Tool execution success.
- Latency.
- Usage metrics