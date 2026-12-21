import { useEffect, useState } from "react";
import { api } from "../../services/api";
import type { AnalyticsOverview } from "../../types";
import { fmtDuration } from "../conversations/HistoryPage";

export default function AnalyticsPage() {
  const [a, setA] = useState<AnalyticsOverview | null>(null);
  const [error, setError] = useState("");
  useEffect(() => {
    api.analytics().then(setA).catch((e) => setError(e.message));
  }, []);

  if (error) return <p className="text-red-400">{error}</p>;
  if (!a) return <p className="text-slate-500">Loading…</p>;

  const cards: [string, string][] = [
    ["Conversations", String(a.total_conversations)],
    ["Failed", String(a.failed_conversations)],
    ["Avg duration", fmtDuration(a.avg_duration_secs == null ? null : Math.round(a.avg_duration_secs))],
    ["Avg latency", a.avg_latency_ms == null ? "—" : `${Math.round(a.avg_latency_ms)} ms`],
    ["Tool success", a.tool_success_rate == null ? "—" : `${Math.round(a.tool_success_rate * 100)}% of ${a.tool_executions}`],
    ["Satisfaction", a.avg_satisfaction == null ? "—" : `${a.avg_satisfaction.toFixed(1)} / 5`],
  ];

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <h1 className="text-xl font-semibold">Analytics</h1>
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        {cards.map(([k, v]) => (
          <div key={k} className="rounded-xl bg-slate-900 p-4">
            <div className="text-sm text-slate-500">{k}</div>
            <div className="text-2xl font-semibold">{v}</div>
          </div>
        ))}
      </div>
      <section>
        <h2 className="mb-2 font-medium">Frequently asked</h2>
        {a.top_questions.length === 0 && <p className="text-sm text-slate-500">Not enough data yet.</p>}
        <ul className="space-y-1 text-sm">
          {a.top_questions.map((q) => (
            <li key={q.question} className="flex justify-between rounded-lg bg-slate-900 px-3 py-2">
              <span>{q.question}</span>
              <span className="text-slate-500">×{q.count}</span>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
