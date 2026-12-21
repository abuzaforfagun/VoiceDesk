export interface User {
  id: string;
  name: string;
  email: string;
  language: string;
  preferences: Record<string, unknown>;
  created_at: string;
}

export interface ConversationSummary {
  id: string;
  status: "connecting" | "active" | "completed" | "failed";
  started_at: string;
  ended_at: string | null;
  duration_secs: number | null;
  summary: string | null;
  feedback_rating: number | null;
}

export interface Message {
  role: "user" | "assistant";
  content: string;
  time_in_call_secs: number | null;
  created_at: string;
}

export interface ToolExecution {
  tool_name: string;
  arguments: unknown;
  result: unknown;
  status: "success" | "error";
  created_at: string;
}

export interface ConversationDetail extends ConversationSummary {
  elevenlabs_conversation_id: string | null;
  avg_latency_ms: number | null;
  feedback_comment: string | null;
  messages: Message[];
  tool_executions: ToolExecution[];
}

export interface VoiceSessionCredential {
  conversation_id: string;
  signed_url: string;
  dynamic_variables: Record<string, string>;
}

export interface AnalyticsOverview {
  total_conversations: number;
  failed_conversations: number;
  avg_duration_secs: number | null;
  avg_latency_ms: number | null;
  tool_executions: number;
  tool_success_rate: number | null;
  avg_satisfaction: number | null;
  top_questions: { question: string; count: number }[];
}

export interface TranscriptMessage {
  role: "user" | "assistant";
  text: string;
}
