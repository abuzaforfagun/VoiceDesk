import type {
  AnalyticsOverview,
  ConversationDetail,
  ConversationSummary,
  User,
  VoiceSessionCredential,
} from "../types";

const TOKEN_KEY = "voicedesk.token";

export const tokenStore = {
  get: () => localStorage.getItem(TOKEN_KEY),
  set: (t: string) => localStorage.setItem(TOKEN_KEY, t),
  clear: () => localStorage.removeItem(TOKEN_KEY),
};

export class ApiError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

let onUnauthorized: () => void = () => {};
export const setUnauthorizedHandler = (fn: () => void) => (onUnauthorized = fn);

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const token = tokenStore.get();
  const res = await fetch(`/api/v1${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...init.headers,
    },
  });
  if (!res.ok) {
    const body = await res.json().catch(() => ({}));
    // A 401 on login/register just means bad credentials, not an expired session.
    if (res.status === 401 && !path.startsWith("/auth/")) onUnauthorized();
    throw new ApiError(res.status, body.error ?? res.statusText);
  }
  return res.json();
}

const post = <T>(path: string, body?: unknown) =>
  request<T>(path, { method: "POST", body: body === undefined ? undefined : JSON.stringify(body) });

export const api = {
  login: (email: string, password: string) =>
    post<{ token: string }>("/auth/login", { email, password }),
  register: (name: string, email: string, password: string) =>
    post<{ token: string }>("/auth/register", { name, email, password }),
  me: () => request<User>("/users/me"),
  updateMe: (patch: Partial<Pick<User, "name" | "language">>) =>
    request<User>("/users/me", { method: "PATCH", body: JSON.stringify(patch) }),
  createVoiceSession: () => post<VoiceSessionCredential>("/voice/session"),
  endConversation: (id: string) => post<{ success: boolean }>(`/conversations/${id}/end`),
  sendFeedback: (id: string, rating: number, comment?: string) =>
    post(`/conversations/${id}/feedback`, { rating, comment }),
  listConversations: (params: { q?: string; status?: string }) => {
    const qs = new URLSearchParams();
    if (params.q) qs.set("q", params.q);
    if (params.status) qs.set("status", params.status);
    return request<ConversationSummary[]>(`/conversations?${qs}`);
  },
  getConversation: (id: string) => request<ConversationDetail>(`/conversations/${id}`),
  analytics: () => request<AnalyticsOverview>("/analytics/overview"),
};

