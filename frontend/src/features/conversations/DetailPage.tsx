import { useEffect, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { api } from "../../services/api";
import type { ConversationDetail } from "../../types";
import { fmtDuration } from "./HistoryPage";

export default function DetailPage() {
  const { id } = useParams();
  const [c, setC] = useState<ConversationDetail | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    if (id) api.getConversation(id).then(setC).catch((e) => setError(e.message));
  }, [id]);

  if (error) return <p className="text-red-400">{error}</p>;
  if (!c) return <p className="text-slate-500">Loading…</p>;

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <Link to="/history" className="text-sm text-slate-400 hover:text-slate-200">← Back</Link>
      <h1 className="text-xl font-semibold">Conversation · {new Date(c.started_at).toLocaleString()}</h1>

      <dl className="grid grid-cols-2 gap-3 rounded-xl bg-slate-900 p-4 text-sm sm:grid-cols-4">
        <Meta k="Status" v={c.status} />
        <Meta k="Duration" v={fmtDuration(c.duration_secs)} />
        <Meta k="Avg latency" v={c.avg_latency_ms ? `${c.avg_latency_ms} ms` : "—"} />
        <Meta k="Rating" v={c.feedback_rating ? `${c.feedback_rating} / 5` : "—"} />
      </dl>
      {c.summary && <p className="rounded-xl bg-slate-900 p-4 text-sm text-slate-300">{c.summary}</p>}

      <section>
        <h2 className="mb-2 font-medium">Transcript</h2>
        {c.messages.length === 0 && <p className="text-sm text-slate-500">Transcript not available yet. It arrives after the call ends.</p>}
        <div className="space-y-2">
          {c.messages.map((m, i) => (
            <div key={i} className={`flex ${m.role === "user" ? "justify-end" : ""}`}>
              <div className={`max-w-[80%] rounded-2xl px-4 py-2 text-sm ${m.role === "user" ? "bg-emerald-700" : "bg-slate-800"}`}>
                <div className="mb-0.5 text-xs opacity-60">
                  {m.role === "user" ? "You" : "Alex"}
                  {m.time_in_call_secs != null && ` · ${m.time_in_call_secs}s`}
                </div>
                {m.content}
              </div>
            </div>
          ))}
        </div>
      </section>

      <section>
        <h2 className="mb-2 font-medium">Tool executions</h2>
        {c.tool_executions.length === 0 && <p className="text-sm text-slate-500">No tools were used.</p>}
        <ul className="space-y-2">
          {c.tool_executions.map((t, i) => (
            <li key={i} className="rounded-xl bg-slate-900 p-3 text-sm">
              <div className="flex justify-between">
                <code className="text-indigo-300">{t.tool_name}</code>
                <span className={t.status === "success" ? "text-emerald-400" : "text-red-400"}>{t.status}</span>
              </div>
              <pre className="mt-2 overflow-x-auto text-xs text-slate-400">{JSON.stringify(t.result, null, 2)}</pre>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}

const Meta = ({ k, v }: { k: string; v: string }) => (
  <div>
    <dt className="text-slate-500">{k}</dt>
    <dd className="font-medium">{v}</dd>
  </div>
);
