import { ConversationProvider } from "@elevenlabs/react";
import { useEffect, useRef, useState } from "react";
import { api } from "../../services/api";
import Waveform from "./Waveform";
import { useVoiceSession, type VoiceState } from "./useVoiceSession";

const LABELS: Record<VoiceState, string> = {
  idle: "Tap the microphone to talk to Alex",
  connecting: "Connecting…",
  listening: "Listening…",
  processing: "Thinking…",
  speaking: "Alex is speaking — talk to interrupt",
  completed: "Conversation ended",
  failed: "Something went wrong",
};

export default function VoicePage() {
  return (
    <ConversationProvider>
      <Voice />
    </ConversationProvider>
  );
}

function Voice() {
  const v = useVoiceSession();
  const bottom = useRef<HTMLDivElement>(null);
  const [rating, setRating] = useState<number | null>(null);

  useEffect(() => {
    bottom.current?.scrollIntoView({ behavior: "smooth" });
  }, [v.transcript]);
  useEffect(() => {
    setRating(null);
  }, [v.conversationId]);

  const rate = (n: number) => {
    setRating(n);
    if (v.conversationId) api.sendFeedback(v.conversationId, n).catch(() => {});
  };

  const ended = !v.active && (v.state === "completed" || v.state === "failed");

  return (
    <div className="mx-auto flex max-w-2xl flex-col items-center gap-6">
      <div role="status" aria-live="polite" className="text-slate-300">{LABELS[v.state]}</div>

      <button
        onClick={v.active ? v.stop : v.start}
        aria-label={v.active ? "End conversation" : "Start conversation"}
        className={`flex h-28 w-28 items-center justify-center rounded-full text-4xl shadow-lg transition ${
          v.active ? "bg-red-600 hover:bg-red-500" : "bg-indigo-600 hover:bg-indigo-500"
        } ${v.state === "listening" ? "ring-4 ring-emerald-400/50" : ""} ${
          v.state === "speaking" ? "ring-4 ring-indigo-400/50" : ""
        }`}
      >
        {v.active ? "■" : "🎙"}
      </button>

      <Waveform getInput={v.getInputByteFrequencyData} getOutput={v.getOutputByteFrequencyData} active={v.active} />

      {v.error && (
        <div role="alert" className="flex w-full items-center justify-between rounded-lg bg-red-950 px-4 py-3 text-sm text-red-300">
          <span>{v.error}</span>
          <button onClick={v.start} className="ml-4 rounded bg-red-800 px-3 py-1 hover:bg-red-700">Try again</button>
        </div>
      )}

      <div className="h-80 w-full space-y-3 overflow-y-auto rounded-2xl bg-slate-900 p-4">
        {v.transcript.length === 0 && <p className="text-sm text-slate-500">The live transcript will appear here.</p>}
        {v.transcript.map((m, i) => (
          <div key={i} className={`flex ${m.role === "user" ? "justify-end" : "justify-start"}`}>
            <div className={`max-w-[80%] rounded-2xl px-4 py-2 text-sm ${m.role === "user" ? "bg-emerald-700" : "bg-slate-800"}`}>
              <div className="mb-0.5 text-xs opacity-60">{m.role === "user" ? "You" : "Alex"}</div>
              {m.text}
            </div>
          </div>
        ))}
        <div ref={bottom} />
      </div>

      {ended && v.state === "completed" && v.conversationId && (
        <div className="flex items-center gap-2 text-sm text-slate-300">
          How was it?
          {[1, 2, 3, 4, 5].map((n) => (
            <button key={n} onClick={() => rate(n)} aria-label={`${n} star${n > 1 ? "s" : ""}`} className={`text-2xl ${rating && n <= rating ? "text-yellow-400" : "text-slate-600 hover:text-yellow-300"}`}>★</button>
          ))}
          {rating && <span className="text-emerald-400">Thanks!</span>}
        </div>
      )}
    </div>
  );
}

