import { useEffect, useRef } from "react";

interface Props {
  getInput: () => Uint8Array;
  getOutput: () => Uint8Array;
  active: boolean;
}

/** Bars driven by live microphone and agent-output frequency data. */
export default function Waveform({ getInput, getOutput, active }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const el = canvas.current;
    if (!el) return;
    const ctx = el.getContext("2d")!;
    let raf = 0;
    const draw = () => {
      ctx.clearRect(0, 0, el.width, el.height);
      const input = active ? getInput() : new Uint8Array(0);
      const output = active ? getOutput() : new Uint8Array(0);
      const bars = 32;
      const w = el.width / bars;
      for (let i = 0; i < bars; i++) {
        const idx = Math.floor((i / bars) * 24);
        const out = (output[idx] ?? 0) / 255;
        const inp = (input[idx] ?? 0) / 255;
        const level = Math.max(out, inp);
        const h = Math.max(4, level * el.height);
        ctx.fillStyle = out >= inp ? "#818cf8" : "#34d399";
        ctx.fillRect(i * w + 2, (el.height - h) / 2, w - 4, h);
      }
      raf = requestAnimationFrame(draw);
    };
    draw();
    return () => cancelAnimationFrame(raf);
  }, [active, getInput, getOutput]);

  return <canvas ref={canvas} width={480} height={80} className="h-20 w-full max-w-md" aria-hidden />;
}
