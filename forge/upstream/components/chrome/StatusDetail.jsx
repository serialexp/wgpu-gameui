import React from "react";

// Body for a StatusBar drop-up. Stacked sections, each optional, in this order:
// title · stack (segmented usage bar + legend) · rows (label/value, optional meter) · spark (bar history vs budget) · footer.
const hueInk = h => "oklch(0.72 0.11 " + h + ")";
const well = { position: "relative", overflow: "hidden", borderRadius: "var(--radius)", background: "rgba(0,0,0,0.45)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)" };
const TONE = { ok: "var(--ok)", warn: "var(--warn-rule)", error: "var(--danger-rule)" };
const Rule = () => <div style={{ height: "1px", margin: "0 -10px", background: "#0a0c0d", boxShadow: "0 1px 0 #262b2f" }} />;

export function StatusDetail({ title, meta, stack, total, rows = [], spark, budget, sparkUnit = "", footer, width = 240 }) {
  const sum = stack ? (total || stack.reduce((a, s) => a + s.value, 0)) : 0;
  const peak = spark ? Math.max(budget || 0, ...spark) * 1.1 : 1;
  const parts = [];
  if (title) parts.push(<div key="t" style={{ display: "flex", alignItems: "baseline", gap: "8px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>
    <span style={{ flex: 1 }}>{title}</span>{meta ? <span style={{ color: "var(--ink-2)", letterSpacing: 0, textTransform: "none", fontSize: "10px" }}>{meta}</span> : null}</div>);
  if (stack) parts.push(<div key="s" style={{ display: "flex", flexDirection: "column", gap: "6px" }}>
    <div style={{ ...well, display: "flex", height: "8px" }}>{stack.map((s, i) => <span key={i} title={s.label} style={{ width: (s.value / sum * 100) + "%", background: hueInk(s.hue ?? 230), boxShadow: "inset -1px 0 0 rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.2)" }} />)}</div>
    {stack.map((s, i) => <div key={i} style={{ display: "flex", alignItems: "center", gap: "7px" }}>
      <span style={{ width: "7px", height: "7px", borderRadius: "1px", background: hueInk(s.hue ?? 230), boxShadow: "inset 0 0 0 1px rgba(0,0,0,0.4)" }} />
      <span style={{ flex: 1, color: "var(--ink-row)" }}>{s.label}</span><span style={{ color: "var(--ink-value)", fontVariantNumeric: "tabular-nums" }}>{s.display ?? s.value}</span></div>)}
  </div>);
  if (rows.length) parts.push(<div key="r" style={{ display: "flex", flexDirection: "column", gap: "5px" }}>{rows.map((r, i) => <div key={i} style={{ display: "flex", flexDirection: "column", gap: "3px" }}>
    <div style={{ display: "flex", alignItems: "baseline", gap: "10px" }}>
      <span style={{ flex: 1, color: r.dim ? "var(--ink-muted)" : "var(--ink-row)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{r.label}</span>
      <span style={{ color: TONE[r.tone] || "var(--ink-value)", fontVariantNumeric: "tabular-nums", whiteSpace: "nowrap", userSelect: r.selectable ? "text" : "none" }}>{r.value}</span>
    </div>
    {r.meter != null ? <div style={{ ...well, height: "4px" }}><span style={{ position: "absolute", inset: "0 auto 0 0", width: Math.min(1, r.meter) * 100 + "%", background: TONE[r.tone] || "var(--accent)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)" }} /></div> : null}
  </div>)}</div>);
  if (spark) parts.push(<div key="g" style={{ display: "flex", flexDirection: "column", gap: "3px" }}>
    <div style={{ ...well, height: "40px", display: "flex", alignItems: "flex-end", gap: "1px", padding: "0 2px" }}>
      {spark.map((v, i) => <span key={i} style={{ flex: 1, minWidth: "1px", height: (v / peak * 100) + "%", background: budget && v > budget ? "var(--warn-rule)" : "var(--accent)", opacity: budget && v > budget ? 1 : 0.8 }} />)}
      {budget ? <span style={{ position: "absolute", left: 0, right: 0, bottom: (budget / peak * 100) + "%", height: "1px", background: "repeating-linear-gradient(90deg, rgba(255,255,255,0.45) 0 3px, transparent 3px 6px)" }} /> : null}
    </div>
    <div style={{ display: "flex", justifyContent: "space-between", fontSize: "9px", color: "var(--ink-dim)" }}><span>{spark.length} frames</span>{budget ? <span>┄ budget {budget}{sparkUnit}</span> : null}</div>
  </div>);
  if (footer) parts.push(<div key="f" style={{ display: "flex", alignItems: "center", gap: "6px" }}>{footer}</div>);
  return (
    <div style={{ width: width + "px", padding: "9px 10px", boxSizing: "border-box", display: "flex", flexDirection: "column", gap: "9px", fontFamily: "var(--font-mono)", fontSize: "10px", lineHeight: "13px" }}>
      {parts.map((p, i) => <React.Fragment key={i}>{i > 1 || (i === 1 && !title) ? <Rule /> : null}{p}</React.Fragment>)}
    </div>
  );
}
