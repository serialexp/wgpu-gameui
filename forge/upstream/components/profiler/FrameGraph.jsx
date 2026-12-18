import React from "react";
import { useWidth, chartMono, chartTip } from "../data/chartKit.js";
import { fmtMs, frameTone } from "./profKit.js";

// Tracy-style frame graph: one 4px bar per frame (1px gap), newest at the right, tone by budget (ok ≤ 1×, warn ≤ 2×, bad).
// Bars past `max` clip with a bright cap. Dashed refs at 1× and 2× budget. Wheel scrolls back through history; "Live" snaps to newest.
// `range` [a, b) in fractional frame indices = the span the timeline is showing → accent wash. Drag selects frames → onRangeChange.
const BAR = 4, GAP = 1, COL = BAR + GAP;
const caps = { fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase" };

export function FrameGraph({ frames = [], budget = 1000 / 60, max, range, onRangeChange, hovered, onHover, firstId = 0, height = 56, summary = true }) {
  const [ref, w] = useWidth();
  const box = React.useRef(null);
  const [own, setOwn] = React.useState(null);
  const [off, setOff] = React.useState(0);
  const [drag, setDrag] = React.useState(null);
  const hot = hovered !== undefined ? hovered : own;
  const setHot = i => { if (hovered === undefined) setOwn(i); if (onHover && i !== hot) onHover(i); };
  const n = frames.length, cols = Math.max(1, Math.floor((w + GAP) / COL));
  const o = Math.max(0, Math.min(off, n - cols));
  const first = Math.max(0, n - cols - o), last = Math.min(n, first + cols);
  const top = max || budget * 3;
  const py = v => Math.round(Math.min(1, v / top) * height);
  const idxAt = cx => Math.max(first, Math.min(last - 1, first + Math.floor(cx / COL)));
  const geo = React.useRef({});
  geo.current = { first, last, n, cols };
  React.useEffect(() => {
    if (!range || !w) return;
    const [a, b] = range;
    if (b <= first || a >= last) setOff(Math.max(0, n - cols - Math.max(0, Math.floor((a + b) / 2 - cols / 2))));
  }, [range && range[0], range && range[1], w, n]);
  React.useEffect(() => {
    const el = box.current; if (!el) return;
    const wh = e => { e.preventDefault(); const d = (Math.abs(e.deltaX) > Math.abs(e.deltaY) ? -e.deltaX : e.deltaY);
      const g = geo.current; setOff(v => Math.max(0, Math.min(g.n - g.cols, Math.max(0, Math.min(v, g.n - g.cols)) + Math.sign(d) * Math.max(1, Math.round(Math.abs(d) / 12))))); };
    el.addEventListener("wheel", wh, { passive: false });
    return () => el.removeEventListener("wheel", wh);
  }, []);
  const down = e => {
    if (!n || e.button !== 0) return;
    const r = box.current.getBoundingClientRect(), a = idxAt(e.clientX - r.left);
    setDrag({ a, b: a });
    const mv = ev => { const b = idxAt(ev.clientX - r.left); setDrag({ a, b }); setHot(b); };
    const up = ev => { window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up);
      const b = idxAt(ev.clientX - r.left); setDrag(null); onRangeChange && onRangeChange([Math.min(a, b), Math.max(a, b) + 1]); };
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
  };
  const move = e => { if (!n) return; const r = box.current.getBoundingClientRect(); setHot(idxAt(e.clientX - r.left)); };
  const shown = drag ? [Math.min(drag.a, drag.b), Math.max(drag.a, drag.b) + 1] : range;
  const wash = shown && w ? { l: Math.max(0, (shown[0] - first) * COL), r: Math.min(cols * COL - GAP, (shown[1] - first) * COL - GAP) } : null;
  const stats = React.useMemo(() => {
    const [a, b] = range && range[1] - range[0] >= 2 ? [Math.max(0, Math.floor(range[0])), Math.min(n, Math.ceil(range[1]))] : [first, last];
    const s = frames.slice(a, b); if (!s.length) return null;
    const sorted = [...s].sort((x, y) => x - y), sum = s.reduce((x, y) => x + y, 0);
    return { a, b, avg: sum / s.length, p99: sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.99))], worst: sorted[sorted.length - 1], over: s.filter(v => v > budget).length, sel: !!(range && range[1] - range[0] >= 2) };
  }, [frames, range && range[0], range && range[1], first, last, budget]);
  const refs = [budget, budget * 2].filter(v => v < top);
  const hx = hot != null && hot >= first && hot < last ? (hot - first) * COL : null;
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "6px", minWidth: 0 }}>
      {summary && stats ? <div style={{ display: "flex", alignItems: "baseline", gap: "14px", flexWrap: "wrap", ...chartMono, color: "var(--ink-2)" }}>
        <span style={{ ...caps, color: "var(--ink-caption)" }}>{stats.sel ? "Selection" : "Frames"} {firstId + stats.a}–{firstId + stats.b - 1}</span>
        <span>avg <span style={{ color: "var(--ink-value)" }}>{fmtMs(stats.avg)}</span></span>
        <span>p99 <span style={{ color: frameTone(stats.p99, budget) }}>{fmtMs(stats.p99)}</span></span>
        <span>worst <span style={{ color: frameTone(stats.worst, budget) }}>{fmtMs(stats.worst)}</span></span>
        <span>{stats.over ? <span style={{ color: "var(--prof-frame-warn)" }}>{stats.over} over budget</span> : "all in budget"}</span>
        <button onClick={() => setOff(0)} disabled={o === 0} style={{ ...caps, marginLeft: "auto", background: "none", border: 0, padding: 0, cursor: o ? "pointer" : "default", display: "flex", alignItems: "center", gap: "5px",
          color: o ? "var(--ink-2)" : "var(--accent)" }}>
          <span style={{ width: "5px", height: "5px", borderRadius: "50%", background: o ? "var(--ink-dim)" : "var(--accent)", boxShadow: o ? "none" : "0 0 5px var(--accent-glow)" }} />{o ? "Back to live" : "Live"}</button>
      </div> : null}
      <div ref={ref} style={{ position: "relative", height: height + "px", background: "var(--prof-well)", borderRadius: "var(--radius)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.6), 0 0 0 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.04)", overflow: "hidden", userSelect: "none" }}>
        {wash && wash.r > wash.l ? <span style={{ position: "absolute", top: 0, bottom: 0, left: wash.l + "px", width: wash.r - wash.l + "px", background: "var(--accent-wash)", boxShadow: "inset 1px 0 0 var(--accent), inset -1px 0 0 var(--accent)" }} /> : null}
        {frames.slice(first, last).map((v, k) => { const i = first + k, h = Math.max(1, py(v)), clip = v > top;
          return <span key={i} style={{ position: "absolute", left: k * COL + "px", bottom: 0, width: BAR + "px", height: h + "px", background: frameTone(v, budget),
            opacity: hot === i ? 1 : 0.82, boxShadow: clip ? "inset 0 2px 0 rgba(255,255,255,0.85)" : hot === i ? "0 0 0 1px var(--ink-value)" : "none" }} />; })}
        {refs.map((v, k) => <React.Fragment key={k}>
          <span style={{ position: "absolute", left: 0, right: 0, bottom: py(v) + "px", height: "1px", background: "repeating-linear-gradient(90deg, rgba(255,255,255,0.32) 0 3px, transparent 3px 6px)", pointerEvents: "none" }} />
          <span style={{ ...chartMono, fontSize: "var(--text-caption)", position: "absolute", left: "4px", bottom: py(v) + 2 + "px", lineHeight: "10px", color: "var(--ink-2)", textShadow: "0 0 3px #000, 0 0 2px #000", pointerEvents: "none" }}>{fmtMs(v)} · {Math.round(1000 / v)} fps</span>
        </React.Fragment>)}
        {hx != null ? <span style={{ position: "absolute", left: hx + 1.5 + "px", top: 0, bottom: 0, width: "1px", background: "rgba(255,255,255,0.14)", pointerEvents: "none" }} /> : null}
        <div ref={box} onMouseDown={down} onMouseMove={move} onMouseLeave={() => { if (!drag) setHot(null); }} style={{ position: "absolute", inset: 0, cursor: "col-resize" }} />
      </div>
      {hx != null && !drag ? <div style={{ position: "relative", height: 0 }}>
        <div style={{ ...chartTip, top: "-" + (height + 6) + "px", transform: "translateY(-100%)", display: "flex", flexDirection: "column", gap: "3px", ...(hx < w / 2 ? { left: hx + "px" } : { right: w - hx - BAR + "px" }) }}>
          <div style={{ display: "flex", gap: "10px" }}><span style={{ color: "var(--ink-max)", fontWeight: 500 }}>Frame {firstId + hot}</span><span style={{ ...chartMono, marginLeft: "auto", color: frameTone(frames[hot], budget) }}>{fmtMs(frames[hot])}</span></div>
          <div style={{ ...chartMono, color: "var(--ink-2)" }}>{(1000 / frames[hot]).toFixed(1)} fps · {frames[hot] > budget ? "+" + fmtMs(frames[hot] - budget) + " over" : fmtMs(budget - frames[hot]) + " headroom"}</div>
        </div></div> : null}
    </div>
  );
}
