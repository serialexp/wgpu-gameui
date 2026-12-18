import React from "react";
import { niceMax, useWidth, DASH, chartMono, chartTip } from "./chartKit.js";

// Small scatter in a sunken well. y runs 0..nice(max); x is 0..1 or a time span (min..max).
// Minimal axes: y max top-left and 0 bottom-left inside the well; optional x span labels underneath.
// Flagged points draw amber and sit above the fit points. Hover snaps to the nearest point within 10px.
const PAD = 8, YL = 14; // YL: y-label column kept clear of points

export function ScatterPlot({ points = [], reference_y, referenceY, referenceLabel = "median", colour = "oklch(0.68 0.1 200)", height = 110, format = v => String(v),
  xLabels, minPoints = 3, emptyLabel = "Not enough readings yet", emptyHint, flaggedLabel = "excluded from fit" }) {
  const [ref, w] = useWidth();
  const [hot, setHot] = React.useState(null);
  const ry = reference_y ?? referenceY;
  const ys = points.map(p => p.y).concat(ry != null ? [ry] : []);
  const max = niceMax(Math.max(0, ...ys) * 1.08);
  const xsr = points.map(p => p.x);
  const unit = xsr.every(x => x >= 0 && x <= 1);
  const x0 = unit ? 0 : Math.min(...xsr), x1 = unit ? 1 : Math.max(...xsr);
  const px = x => PAD + YL + (x1 > x0 ? (x - x0) / (x1 - x0) : 0.5) * Math.max(0, w - PAD * 2 - YL * 2);
  const py = y => height - PAD - (y / max) * (height - PAD * 2);
  const enough = points.length >= minPoints;
  const order = points.map((p, i) => i).sort((a, b) => (points[a].flagged ? 1 : 0) - (points[b].flagged ? 1 : 0));
  const move = e => {
    const r = e.currentTarget.getBoundingClientRect(), mx = e.clientX - r.left, my = e.clientY - r.top;
    let best = null, bd = 100;
    points.forEach((p, i) => { const d = (px(p.x) - mx) ** 2 + (py(p.y) - my) ** 2; if (d < bd) { bd = d; best = i; } });
    setHot(best);
  };
  const hp = hot != null ? points[hot] : null;
  const plate = { background: "var(--well-deep)", padding: "0 3px", borderRadius: "1px", zIndex: 2, pointerEvents: "none", boxShadow: "0 0 0 1px rgba(0,0,0,0.35)" };
  const axis = { ...chartMono, ...plate, fontSize: "var(--text-caption)", position: "absolute", left: "3px", lineHeight: "10px", color: "var(--ink-dim)" };
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "4px", minWidth: 0 }}>
      <div ref={ref} onMouseMove={enough ? move : undefined} onMouseLeave={() => setHot(null)} style={{ position: "relative", height: height + "px", borderRadius: "var(--radius)",
        background: "var(--well-deep)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset)", boxSizing: "border-box", userSelect: "none" }}>
        {enough ? <><span style={{ ...axis, top: "4px" }}>{format(max)}</span><span style={{ ...axis, bottom: "4px" }}>0</span></> : null}
        {ry != null && enough ? <>
          <span style={{ position: "absolute", left: PAD + YL + "px", right: PAD + YL + "px", top: py(ry) + "px", height: "1px", background: DASH("var(--ink-glyph)") }} />
          <span style={{ ...chartMono, fontSize: "var(--text-caption)", ...plate, position: "absolute", right: "3px", top: py(ry) - 5 + "px", lineHeight: "10px", color: "var(--ink-glyph)" }}>{referenceLabel} {format(ry)}</span>
        </> : null}
        {w ? order.map(i => { const p = points[i], h = hot === i, s = h ? 7 : 5;
          return <span key={i} style={{ position: "absolute", left: px(p.x) - s / 2 + "px", top: py(p.y) - s / 2 + "px", width: s + "px", height: s + "px", borderRadius: "50%",
            background: p.flagged ? "var(--warn-meta)" : colour, boxShadow: h ? "0 0 0 1px rgba(0,0,0,0.8), 0 0 0 2px var(--ink-value)" : "0 0 0 1px rgba(0,0,0,0.75)", opacity: enough ? 1 : 0.5 }} />; }) : null}
        {!enough ? <div style={{ position: "absolute", inset: 0, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "4px", textAlign: "center", padding: "0 12px" }}>
          <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{emptyLabel}</span>
          <span style={{ ...chartMono, color: "var(--ink-dim)" }}>{emptyHint || points.length + " of " + minPoints + " readings"}</span>
        </div> : null}
        {hp ? <div style={{ ...chartTip, top: Math.max(0, py(hp.y) - 8) + "px", transform: "translateY(-100%)", ...(px(hp.x) < w / 2 ? { left: px(hp.x) - 8 + "px" } : { right: w - px(hp.x) - 8 + "px" }) }}>
          <div style={{ display: "flex", gap: "8px", alignItems: "baseline" }}><span style={{ ...chartMono, color: "var(--ink-max)" }}>{format(hp.y)}</span>
            {hp.flagged ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--warn-meta)" }}>{flaggedLabel}</span> : null}</div>
          {hp.tip ? <div style={{ color: "var(--ink-2)", marginTop: "2px" }}>{hp.tip}</div> : null}
        </div> : null}
      </div>
      {xLabels ? <div style={{ ...chartMono, fontSize: "var(--text-caption)", display: "flex", justifyContent: "space-between", color: "var(--ink-dim)", padding: "0 2px" }}>{xLabels.map((l, i) => <span key={i}>{l}</span>)}</div> : null}
    </div>
  );
}
