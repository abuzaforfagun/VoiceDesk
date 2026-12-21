import { useConversationControls, useConversationMode, useConversationStatus } from "@elevenlabs/react";
import { useCallback, useRef, useState } from "react";
import { api } from "../../services/api";
import type { TranscriptMessage } from "../../types";

/** Mirrors the backend's ConversationState, derived only from real session events. */
export type VoiceState =
  | "idle"
  | "connecting"
  | "listening"
  | "processing"
  | "speaking"
  | "completed"
  | "failed";

/**
 * The only place that touches the ElevenLabs SDK. Must run under <ConversationProvider>.
 */
export function useVoiceSession() {
  const { startSession, endSession, getInputByteFrequencyData, getOutputByteFrequencyData } =
    useConversationControls();
  const { status } = useConversationStatus();
  const { isSpeaking } = useConversationMode();

  const [transcript, setTranscript] = useState<TranscriptMessage[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [conversationId, setConversationId] = useState<string | null>(null);
  const [finished, setFinished] = useState<"completed" | "failed" | null>(null);
  const endingRef = useRef(false);

  const start = useCallback(async () => {
    setError(null);
    setFinished(null);
    setTranscript([]);
    endingRef.current = false;

    try {
      // Ask for the mic first so a denial gives a clear message, not a generic connection error.
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      stream.getTracks().forEach((t) => t.stop());
    } catch {
      setError("Microphone access was denied. Allow it in your browser settings and try again.");
      setFinished("failed");
      return;
    }

    try {
      const session = await api.createVoiceSession();
      setConversationId(session.conversation_id);
      startSession({
        signedUrl: session.signed_url,
        dynamicVariables: session.dynamic_variables,
        onMessage: ({ role, message }) =>
          setTranscript((prev) => [...prev, { role: role === "user" ? "user" : "assistant", text: message }]),
        onError: (message) => {
          setError(typeof message === "string" ? message : "The voice connection failed.");
          setFinished("failed");
        },
        onDisconnect: () => {
          // A disconnect we did not request (network drop, server timeout) is reported as such.
          if (!endingRef.current) {
            setError((e) => e ?? "The connection was lost.");
            setFinished("failed");
          }
          api.endConversation(session.conversation_id).catch(() => {});
        },
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Could not start the session.");
      setFinished("failed");
    }
  }, [startSession]);

  const stop = useCallback(() => {
    endingRef.current = true;
    endSession();
    setFinished("completed");
  }, [endSession]);

  const lastRole = transcript[transcript.length - 1]?.role;
  let state: VoiceState;
  if (status === "connecting") state = "connecting";
  else if (status === "connected") {
    state = isSpeaking ? "speaking" : lastRole === "user" ? "processing" : "listening";
  } else state = finished ?? "idle";

  return {
    state,
    transcript,
    error,
    conversationId,
    start,
    stop,
    active: status === "connecting" || status === "connected",
    getInputByteFrequencyData,
    getOutputByteFrequencyData,
  };
}
