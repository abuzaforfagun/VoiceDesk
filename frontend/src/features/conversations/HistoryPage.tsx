import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api } from "../../services/api";
import type { ConversationSummary } from "../../types";

export const fmtDuration = (s: number | null) =>
  s == null ? "—" : s >= 60 ? `${Math.floor(s / 60)}m ${s % 60}s` : `${s}s`;

const STATUS_STYLE: Record<string, string> = {
  completed: "bg-emerald-900 text-emerald-300",
  failed: "bg-red-900 text-red-300",
  active: "bg-indigo-900 text-indigo-300",
  connecting: "bg-slate-800 text-slate-300",
};

export default function HistoryPage() {
  const [items, setItems] = useState<ConversationSummary[] | null>(null);
  const [q, setQ] = useState("");
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    // Debounce typing so we do not query on every keystroke.
    const t = setTimeout(() => {
      api.listConversations({ q, status }).then(setItems).catch((e) => setError(e.message));
    }, 250);
    return () => clearTimeout(t);
  }, [q, status]);

  return (
    <div className="mx-auto max-w-3xl space-y-4">
      <h1 className="text-xl font-semibold">Conversation history</h1>
      <div className="flex gap-2">
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Search transcripts…" className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-3 py-2" />
        <select value={status} onChange={(e) => setStatus(e.target.value)} className="rounded-lg border border-slate-700 bg-slate-900 px-3">
          <option value="">All statuses</option>
          <option value="completed">Completed</option>
          <option value="failed">Failed</option>
          <option value="active">Active</option>
        </select>
      </div>
      {error && <p className="text-red-400">{error}</p>}
      {items?.length === 0 && <p className="text-slate-500">No conversations found.</p>}
      <ul className="space-y-2">
        {items?.map((c) => (
          <li key={c.id}>
            <Link to={`/history/${c.id}`} className="flex items-center justify-between rounded-xl bg-slate-900 p-4 hover:bg-slate-800">
              <div>
                <div className="font-medium">{new Date(c.started_at).toLocaleString()}</div>
                <div className="text-sm text-slate-400">{c.summary ?? "No summary yet"}</div>
              </div>
              <div className="flex items-center gap-3 text-sm">
                <span className="text-slate-400">{fmtDuration(c.duration_secs)}</span>
                <span className={`rounded-full px-2 py-0.5 text-xs ${STATUS_STYLE[c.status]}`}>{c.status}</span>
              </div>
            </Link>
          </li>
        ))}
      </ul>
    </div>
  );
}
