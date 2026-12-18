import React from "react";
import { hudGlass } from "./HudBar.jsx";

const mono = { fontFamily: "var(--font-mono)" };
const AXC = { x: "var(--axis-x)", y: "var(--axis-y)", z: "var(--axis-z)" };
const MODE = { move: { glyph: "✥", label: "Move" }, rotate: { glyph: "⟳", label: "Rotate" }, scale: { glyph: "⤢", label: "Scale" } };
const fmt = (n, p) => (n >= 0 ? "+" : "−") + Math.abs(n).toFixed(p);

// Live readout beside the cursor while a transform drag is in flight. Positioned at x/y inside the viewport.
// axis: "x" | "y" | "z" | "xy" | "xz" | "yz" | null (free). values: [dx, dy, dz] (or one value for rotate / uniform scale). typed: numeric entry in progress.
export function TransformReadout({ mode = "move", axis, values = [0, 0, 0], unit, precision = 2, snap, typed, x = 0, y = 0, hints = true }) {
  const m = MODE[mode] || MODE.move, u = unit ?? (mode === "rotate" ? "°" : mode === "scale" ? "×" : "m");
  const axes = axis ? axis.split("") : null, ids = ["x", "y", "z"];
  const shown = values.length === 1 ? [{ id: axes ? axes[0] : null, v: values[0] }] : ids.map((id, i) => ({ id, v: values[i] })).filter(e => !axes || axes.includes(e.id));
  return (
    <div style={{ position: "absolute", left: x + 16 + "px", top: y + 14 + "px", zIndex: "var(--z-overlay)", pointerEvents: "none", display: "flex", flexDirection: "column", gap: "3px", padding: "4px 7px 5px", ...hudGlass, whiteSpace: "nowrap" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "7px" }}>
        <span style={{ fontSize: "10.5px", color: "var(--ink-title)", textShadow: "var(--carve)" }}><span style={{ color: "var(--accent-tick)", marginRight: "4px" }}>{m.glyph}</span>{m.label}</span>
        {axes ? <span style={{ display: "flex", gap: "2px" }}>{axes.map(a => <span key={a} style={{ ...mono, fontSize: "8.5px", fontWeight: 700, padding: "0 3px", borderRadius: "2px", background: AXC[a], color: "#0a0d0f" }}>{a.toUpperCase()}</span>)}</span>
          : <span style={{ ...mono, fontSize: "8.5px", color: "var(--ink-caption)" }}>free</span>}
        {snap ? <span style={{ ...mono, fontSize: "8.5px", color: "var(--accent-tick)" }}>snap {snap}</span> : null}
      </div>
      <div style={{ display: "flex", alignItems: "baseline", gap: "9px", ...mono, fontSize: "11px", color: "var(--ink-value)" }}>
        {typed != null ? (
          <span style={{ color: "var(--ink-max)" }}>{typed}<span style={{ display: "inline-block", width: "1px", height: "11px", marginLeft: "1px", verticalAlign: "-1px", background: "var(--accent)" }}></span><span style={{ color: "var(--ink-dim)", marginLeft: "3px" }}>{u}</span></span>
        ) : shown.map(e => (
          <span key={e.id || "v"} style={{ display: "flex", alignItems: "baseline", gap: "3px" }}>
            {e.id ? <span style={{ fontSize: "8.5px", color: AXC[e.id] }}>{e.id.toUpperCase()}</span> : null}
            {mode === "scale" ? e.v.toFixed(precision) : fmt(e.v, precision)}<span style={{ color: "var(--ink-dim)" }}>{u}</span>
          </span>
        ))}
      </div>
      {hints ? <div style={{ ...mono, fontSize: "8.5px", color: "var(--ink-caption)" }}>{typed != null ? "Enter apply · Esc cancel" : "X Y Z axis · ⇧ plane · type a value · Esc cancel"}</div> : null}
    </div>
  );
}

// Rubber-band selection box. mode: replace | add (⇧) | subtract (Ctrl). count: objects inside so far.
export function SelectionMarquee({ x0, y0, x1, y1, mode = "replace", count }) {
  const l = Math.min(x0, x1), t = Math.min(y0, y1), w = Math.abs(x1 - x0), h = Math.abs(y1 - y0);
  const badge = mode === "add" ? "+" : mode === "subtract" ? "−" : null;
  return (
    <div style={{ position: "absolute", left: l + "px", top: t + "px", width: w + "px", height: h + "px", zIndex: "var(--z-overlay)", pointerEvents: "none", boxSizing: "border-box",
      border: "1px " + (mode === "subtract" ? "dashed" : "solid") + " var(--accent)", background: mode === "subtract" ? "rgba(0,0,0,0.12)" : "var(--accent-ring)", boxShadow: "0 0 0 1px rgba(0,0,0,0.45)" }}>
      {badge || count != null ? (
        <span style={{ position: "absolute", left: x1 >= x0 ? "100%" : "auto", right: x1 >= x0 ? "auto" : "100%", top: y1 >= y0 ? "100%" : "auto", bottom: y1 >= y0 ? "auto" : "100%", margin: "3px",
          display: "flex", gap: "4px", alignItems: "center", padding: "0 5px", height: "14px", ...hudGlass, ...mono, fontSize: "9px", color: "var(--accent-tick)", whiteSpace: "nowrap" }}>
          {badge ? <span style={{ fontWeight: 700 }}>{badge}</span> : null}{count != null ? count + " " + (count === 1 ? "object" : "objects") : null}
        </span>
      ) : null}
    </div>
  );
}

// Point-to-point measurement in screen space. label: the world distance, e.g. "4.25 m". Ends snap-marked when `snapped`.
export function MeasureLine({ a, b, label, snapped = [false, false] }) {
  const mx = (a.x + b.x) / 2, my = (a.y + b.y) / 2, len = Math.hypot(b.x - a.x, b.y - a.y), ang = Math.atan2(b.y - a.y, b.x - a.x) * 180 / Math.PI;
  const end = (p, s) => <span style={{ position: "absolute", left: p.x - 4 + "px", top: p.y - 4 + "px", width: "8px", height: "8px", boxSizing: "border-box", border: "1.5px solid #f1f5f9", borderRadius: s ? "1px" : "50%", transform: s ? "rotate(45deg)" : "none", background: s ? "var(--warn-meta)" : "rgba(10,13,15,0.6)", boxShadow: "0 0 0 1px rgba(0,0,0,0.6)" }}></span>;
  return (
    <div style={{ position: "absolute", inset: 0, zIndex: "var(--z-overlay)", pointerEvents: "none" }}>
      <span style={{ position: "absolute", left: a.x + "px", top: a.y - 0.75 + "px", width: len + "px", height: "1.5px", transformOrigin: "0 50%", transform: "rotate(" + ang + "deg)",
        backgroundImage: "repeating-linear-gradient(90deg, #f1f5f9 0 6px, transparent 6px 9px)", filter: "drop-shadow(0 0 1px rgba(0,0,0,0.9))" }}></span>
      {end(a, snapped[0])}{end(b, snapped[1])}
      {label ? <span style={{ position: "absolute", left: mx + "px", top: my + "px", transform: "translate(-50%, -50%)", padding: "1px 6px", ...hudGlass, ...mono, fontSize: "10px", color: "var(--ink-max)", whiteSpace: "nowrap" }}>{label}</span> : null}
    </div>
  );
}

// Corner stats. rows: [{ label, value, budget?, warn? }] — over budget (or warn) turns the row amber.
export function ViewportStats({ rows = [], title }) {
  return (
    <div style={{ display: "inline-grid", gridTemplateColumns: "auto auto", columnGap: "12px", rowGap: "1px", padding: "4px 8px 5px", ...hudGlass, ...mono, fontSize: "9.5px", pointerEvents: "none" }}>
      {title ? <span style={{ gridColumn: "1 / -1", fontSize: "8.5px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)", marginBottom: "2px" }}>{title}</span> : null}
      {rows.map(r => {
        const hot = r.warn || (r.budget != null && typeof r.value === "number" && r.value > r.budget);
        return (
          <React.Fragment key={r.label}>
            <span style={{ color: hot ? "var(--warn-meta)" : "var(--ink-caption)" }}>{r.label}</span>
            <span style={{ textAlign: "right", color: hot ? "var(--warn-banner-ink)" : "var(--ink-value)" }}>
              {typeof r.value === "number" ? r.value.toLocaleString("en-US") : r.value}
              {r.budget != null ? <span style={{ color: hot ? "var(--warn-meta)" : "var(--ink-disabled)" }}> / {r.budget.toLocaleString("en-US")}</span> : null}
            </span>
          </React.Fragment>
        );
      })}
    </div>
  );
}
