import React from "react";
import { useDrag } from "./useDrag.js";
import { FieldLabel } from "./FieldLabel.jsx";
import { useFocusRing, ringStyle } from "../layout/focus.js";

// Mixed: bare sunken track, no fill, no knob, "—" readout, rejects drags.
// Keyboard: ←/→ step 0.01 (⇧ 0.1), Home/End to the ends. Ring on the knob.
// Track thickness = --slider-track; knob scales with it. Outer row pads the drag area to --hit-min.
export function Slider({ label, value = 0.5, onChange, mixed = false, format = v => v.toFixed(2) }) {
  const track = React.useRef(null);
  const [ring, fp] = useFocusRing();
  const [drag, start] = useDrag(e => {
    const r = track.current.getBoundingClientRect();
    onChange && onChange(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)));
  });
  const key = e => {
    const s = e.shiftKey ? 0.1 : 0.01;
    const n = e.key === "ArrowRight" || e.key === "ArrowUp" ? value + s : e.key === "ArrowLeft" || e.key === "ArrowDown" ? value - s : e.key === "Home" ? 0 : e.key === "End" ? 1 : null;
    if (n == null) return;
    e.preventDefault();
    onChange && onChange(Math.round(Math.min(1, Math.max(0, n)) * 1000) / 1000);
  };
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "6px" }}>
      {label ? <FieldLabel value={mixed ? "—" : format(value)}>{label}</FieldLabel> : null}
      <div onMouseDown={mixed ? undefined : start} tabIndex={mixed ? -1 : 0} role="slider" aria-label={label} aria-valuemin={0} aria-valuemax={1} aria-valuenow={mixed ? undefined : value}
        onKeyDown={mixed ? undefined : key} {...fp} style={{ display: "flex", alignItems: "center", minHeight: "var(--hit-min)", outline: "none", cursor: mixed ? "default" : "pointer" }}>
      <div ref={track}
        style={{ position: "relative", flex: 1, height: "var(--slider-track)", borderRadius: "3px", background: "rgba(0,0,0,0.55)",
        border: "1px solid var(--well-border)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.06)", cursor: mixed ? "default" : "pointer" }}>
        {mixed ? null : <>
          <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, right: (100 - value * 100) + "%", borderRadius: "2px",
            background: drag ? "linear-gradient(180deg, var(--accent-fill-live-top), var(--accent-fill-live-bottom))" : "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))" }} />
          <div style={drag
            ? { position: "absolute", top: "50%", transform: "translateY(-50%)", left: value * 100 + "%", width: "calc(var(--slider-track) + 6px)", height: "calc(var(--slider-track) + 8px)", marginLeft: "calc(var(--slider-track) / -2 - 3px)", borderRadius: "var(--radius)", background: "linear-gradient(180deg, #cfd6dd, #f1f5f9)", border: "1px solid rgba(0,0,0,0.65)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.35), 0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.28)" }
            : { position: "absolute", top: "50%", transform: "translateY(-50%)", left: value * 100 + "%", width: "calc(var(--slider-track) + 6px)", height: "calc(var(--slider-track) + 9px)", marginLeft: "calc(var(--slider-track) / -2 - 3px)", borderRadius: "var(--radius)", background: "linear-gradient(180deg, #f1f5f9, #c6ced5)", border: "1px solid rgba(0,0,0,0.55)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.8), 0 1px 3px rgba(0,0,0,0.6)", ...ringStyle(ring) }} />
        </>}
      </div>
      </div>
    </div>
  );
}
