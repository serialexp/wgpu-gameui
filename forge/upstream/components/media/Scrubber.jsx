import React from "react";
import { useDrag } from "../forms/useDrag.js";
import { useFocusRing, ringStyle } from "../layout/focus.js";
import { fmtTime } from "./useMedia.js";

// Timeline track: buffered (dim) under played (accent). Knob always visible (Forge never hides controls); knob={false} for a bare meter.
// Hover shows the time under the pointer. Seeks live while dragging; onScrub(true/false) brackets the drag.
// Keyboard: ←/→ step (⇧ ×6), Home/End.
export function Scrubber({ value = 0, max = 1, buffered, onSeek, onScrub, step, format = fmtTime, knob = true, label = "Seek", disabled = false, tip = true }) {
  const track = React.useRef(null);
  const [hover, setHover] = React.useState(null);
  const [ring, fp] = useFocusRing();
  const at = e => { const r = track.current.getBoundingClientRect(); return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * max; };
  const [drag, start] = useDrag(e => { onSeek && onSeek(at(e)); setHover(at(e)); });
  const was = React.useRef(false);
  React.useEffect(() => { if (was.current !== drag) { was.current = drag; onScrub && onScrub(drag); } }, [drag]);
  const st = step != null ? step : max > 30 ? 5 : max / 50;
  const key = e => {
    const s = e.shiftKey ? st * 6 : st;
    const n = e.key === "ArrowRight" ? value + s : e.key === "ArrowLeft" ? value - s : e.key === "Home" ? 0 : e.key === "End" ? max : null;
    if (n == null) return;
    e.preventDefault(); onSeek && onSeek(Math.min(max, Math.max(0, n)));
  };
  const pct = v => (max > 0 ? Math.min(1, Math.max(0, v / max)) * 100 : 0) + "%";
  const showKnob = !disabled && knob;
  return (
    <div role="slider" aria-label={label} aria-valuemin={0} aria-valuemax={max} aria-valuenow={value} aria-valuetext={format(value)} tabIndex={disabled ? -1 : 0}
      onKeyDown={disabled ? undefined : key} {...fp} onMouseDown={disabled ? undefined : start}
      onMouseMove={e => !disabled && track.current && setHover(at(e))} onMouseLeave={() => setHover(null)}
      style={{ position: "relative", display: "flex", alignItems: "center", flex: 1, minWidth: 0, minHeight: "var(--hit-min)", outline: "none", cursor: disabled ? "default" : "pointer", opacity: disabled ? 0.5 : 1 }}>
      <div ref={track} style={{ position: "relative", flex: 1, height: "var(--slider-track)", borderRadius: "3px", background: "rgba(0,0,0,0.55)", border: "1px solid var(--well-border)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.06)" }}>
        {buffered != null ? <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: pct(buffered), borderRadius: "2px", background: "rgba(255,255,255,0.2)" }}></div> : null}
        {hover != null && !drag ? <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: pct(hover), borderRadius: "2px", background: "rgba(255,255,255,0.08)" }}></div> : null}
        <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: pct(value), borderRadius: "2px", background: drag ? "linear-gradient(180deg, var(--accent-fill-live-top), var(--accent-fill-live-bottom))" : "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))" }}></div>
        {showKnob ? <div style={{ position: "absolute", top: "50%", left: pct(value), transform: "translate(-50%, -50%)", width: "calc(var(--slider-track) + 5px)", height: "calc(var(--slider-track) + 5px)", borderRadius: "50%", background: drag ? "linear-gradient(180deg, #cfd6dd, #f1f5f9)" : "linear-gradient(180deg, #f1f5f9, #c6ced5)", border: "1px solid rgba(0,0,0,0.6)", boxShadow: drag ? "0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.28)" : "inset 0 1px 0 rgba(255,255,255,0.8), 0 1px 3px rgba(0,0,0,0.6)", ...ringStyle(ring) }}></div> : null}
      </div>
      {tip && hover != null && !disabled ? <div style={{ position: "absolute", bottom: "calc(50% + 10px)", left: pct(hover), transform: "translateX(-50%)", padding: "2px 5px", borderRadius: "2px", background: "var(--surface-tooltip)", border: "1px solid var(--edge-hard)", boxShadow: "0 2px 6px rgba(0,0,0,0.5)", font: "10px var(--font-mono)", color: "var(--ink-value)", whiteSpace: "nowrap", pointerEvents: "none" }}>{format(hover)}</div> : null}
    </div>
  );
}
