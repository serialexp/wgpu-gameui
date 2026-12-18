import React from "react";
import { niceMax, useWidth, HATCH, seriesFill, DASH, chartMono, chartTip, LINE } from "./chartKit.js";

// Stacked vertical bars. Bars share width evenly (gap 3px, 1px past 40 bars), capped at maxBarWidth.
// Segment edges snap to whole px; a non-zero bar is never under 2px (drawn in its largest series).
// A lone outlier (> 3x the next tallest) is clipped with a break and its value labelled.
// Optional overlay: one value per bar on its own right-hand axis (same thirds), drawn as a line + dots through bar centres.
// X labels adapt: as many as fit at ~64px, anchored on the newest bar. Current bar: hatched + accent "now" tick.
const XL = 16, PAD = 10;

export function BarChart({ bars = [], series = [], format = v => String(Math.round(v)), height = 190, hovered, onHover, legend = true,
  referenceLabel = "cap (estimated)", emptyLabel = "No usage in this range", zeroLabel = "No usage in any bucket", maxBarWidth = 56, overlay }) {
  const [ref, w] = useWidth();
  const [own, setOwn] = React.useState(null);
  const [ptr, setPtr] = React.useState(false);
  const [hs, setHs] = React.useState(null);
  const hot = hovered !== undefined ? hovered : own;
  const setHot = i => { if (hovered === undefined) setOwn(i); if (onHover && i !== hot) onHover(i); };
  const n = bars.length;
  const totals = bars.map(b => (b.segments || []).reduce((a, v) => a + (v || 0), 0));
  const peaks = bars.map((b, i) => Math.max(totals[i], b.reference || 0));
  const sorted = [...peaks].sort((a, b) => b - a);
  const outlier = n >= 4 && sorted[1] > 0 && sorted[0] > 3 * sorted[1];
  const allZero = n > 0 && !(sorted[0] > 0);
  const max = niceMax(outlier ? sorted[1] * 1.15 : sorted[0]);
  const ticks = [0, 1, 2, 3].map(k => ({ k, y: Math.round(height * k / 3), label: allZero ? (k ? "" : format(0)) : format(max * k / 3) }));
  const ov = overlay && overlay.values && n ? overlay : null;
  const ovC = ov ? ov.colour || ov.color || "var(--ink-max)" : null;
  const ovFmt = (ov && ov.format) || (v => String(Math.round(v)));
  const ovMax = ov ? (ov.max ?? niceMax(Math.max(0, ...ov.values.filter(v => v != null)))) : 1;
  const ovTicks = ov ? [1, 2, 3].map(k => ({ k, y: Math.round(height * k / 3), label: ovFmt(ovMax * k / 3) })).concat([{ k: 0, y: 0, label: ovFmt(0) }]) : [];
  const rg = ov ? Math.max(24, Math.max(...ovTicks.map(t => String(t.label).length)) * 6 + 8) : 0;
  const gutter = n ? Math.max(24, Math.max(...ticks.map(t => String(t.label).length)) * 6 + 8) : 0;
  const plotW = Math.max(0, w - gutter - rg);
  const slot = n ? plotW / n : 0;
  const bw = Math.max(1, Math.min(slot - (n > 40 ? 1 : 3), maxBarWidth));
  const cx = i => gutter + (i + 0.5) * slot;
  const sc = height / max;
  const geo = bars.map((b, i) => {
    const t = totals[i], clipped = t * sc > height + 0.5, s = clipped ? height / t : sc;
    let cum = 0, prev = 0, segs = [];
    (b.segments || []).forEach((v, si) => { cum += v || 0; const y = Math.round(cum * s); if (y > prev) segs.push({ si, y: prev, h: y - prev }); prev = y; });
    if (t > 0 && prev < 2) { const big = b.segments.indexOf(Math.max(...b.segments)); segs = [{ si: big, y: 0, h: 2 }]; prev = 2; }
    const r = b.reference != null ? Math.min(height, Math.round(b.reference * sc)) : null;
    return { segs, h: prev, clipped, r, t };
  });
  const maxLabels = Math.max(2, Math.floor(plotW / 64));
  const step = Math.max(1, Math.ceil(n / maxLabels));
  const xs = bars.map((b, i) => i).filter(i => (n - 1 - i) % step === 0);
  const hasRef = bars.some(b => b.reference != null), hasCur = bars.some(b => b.current);
  const move = e => { if (!slot) return; const r = e.currentTarget.getBoundingClientRect(); const i = Math.floor((e.clientX - r.left) / slot); setPtr(true); setHot(i >= 0 && i < n ? i : null); };
  const leave = () => { setPtr(false); setHot(null); };
  const top = PAD + (outlier ? 4 : 0);
  const caption = !n ? emptyLabel : allZero ? zeroLabel : null;
  const tb = ptr && hot != null && bars[hot] ? bars[hot] : null;
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "8px", minWidth: 0 }}>
      <div ref={ref} style={{ position: "relative", height: top + height + XL + "px", userSelect: "none" }}>
        {ticks.map(t => <React.Fragment key={t.k}>
          <span style={{ position: "absolute", left: gutter + "px", right: rg + "px", bottom: XL + t.y + "px", height: "1px", background: t.k ? "rgba(255,255,255,0.05)" : "rgba(255,255,255,0.14)", boxShadow: t.k ? "none" : "0 1px 0 rgba(0,0,0,0.5)" }} />
          {n && t.label !== "" ? <span style={{ ...chartMono, position: "absolute", left: 0, width: gutter - 6 + "px", textAlign: "right", bottom: XL + t.y - 6 + "px", lineHeight: "12px", color: "var(--ink-dim)" }}>{t.label}</span> : null}
        </React.Fragment>)}
        {ovTicks.map(t => <span key={"o" + t.k} style={{ ...chartMono, position: "absolute", left: w - rg + 6 + "px", width: rg - 6 + "px", bottom: XL + t.y - 6 + "px", lineHeight: "12px", color: ovC, opacity: 0.85 }}>{t.label}</span>)}
        {caption ? <span style={{ position: "absolute", left: gutter + "px", right: 0, top: top + "px", height: height + "px", display: "flex", alignItems: "center", justifyContent: "center",
          fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{caption}</span> : null}
        {bars.map((b, i) => {
          const g = geo[i], dim = hot != null && hot !== i, left = cx(i) - bw / 2;
          return <React.Fragment key={i}>
            {g.h ? <div style={{ position: "absolute", left: left + "px", width: bw + "px", bottom: XL + "px", height: g.h + "px", opacity: dim ? 0.45 : 1,
              WebkitMaskImage: g.clipped ? "linear-gradient(to top, #000 calc(100% - 11px), transparent calc(100% - 11px), transparent calc(100% - 8px), #000 calc(100% - 8px))" : undefined,
              maskImage: g.clipped ? "linear-gradient(to top, #000 calc(100% - 11px), transparent calc(100% - 11px), transparent calc(100% - 8px), #000 calc(100% - 8px))" : undefined }}>
              {g.segs.map(s => <span key={s.si} style={{ position: "absolute", left: 0, right: 0, bottom: s.y + "px", height: s.h + "px", ...seriesFill(series[s.si] || {}),
                opacity: hs != null && hs !== s.si ? 0.25 : 1 }} />)}
              {b.current ? <span style={{ position: "absolute", inset: 0, backgroundImage: HATCH }} /> : null}
              <span style={{ position: "absolute", left: 0, right: 0, top: 0, height: "1px", background: "rgba(255,255,255,0.22)" }} />
            </div> : <span style={{ position: "absolute", left: left + "px", width: bw + "px", bottom: XL + "px", height: "1px", background: "var(--ink-dim)", opacity: dim ? 0.45 : 1 }} />}
            {g.clipped ? <span style={{ ...chartMono, fontSize: "var(--text-caption)", position: "absolute", left: cx(i) + "px", transform: "translateX(-50%)", top: "0px", lineHeight: "10px", color: "var(--ink-value)" }}>▲ {format(g.t)}</span> : null}
            {g.r != null ? <span style={{ position: "absolute", left: left - 2 + "px", width: bw + 4 + "px", bottom: XL + g.r + "px", height: "1px", background: DASH("var(--ink-value)"), opacity: dim ? 0.45 : 0.85,
              boxShadow: "0 1px 0 rgba(0,0,0,0.55), 0 -1px 0 rgba(0,0,0,0.55)" }} /> : null}
            {b.current ? <span style={{ position: "absolute", left: left + "px", width: bw + "px", bottom: XL - 3 + "px", height: "2px", background: "var(--accent)", boxShadow: "0 0 4px var(--accent-glow)" }} /> : null}
          </React.Fragment>;
        })}
        {ov && w ? <OverlayLine ov={ov} colour={ovC} n={n} cx={cx} py={v => top + height - Math.min(1, Math.max(0, v / ovMax)) * height} hot={hot} total={top + height + XL} w={w}
          opacity={hs != null && hs !== "ov" ? 0.25 : 1} /> : null}
        {xs.map(i => {
          const c = cx(i), edgeL = c - gutter < 28, edgeR = w - rg - c < 28;
          return <span key={i} style={{ ...chartMono, fontSize: "var(--text-caption)", position: "absolute", bottom: 0, lineHeight: "12px", left: edgeR ? "auto" : (edgeL ? Math.max(gutter, c - bw / 2) : c) + "px",
            right: edgeR ? Math.max(rg, w - c - bw / 2) + "px" : "auto", transform: edgeL || edgeR ? "none" : "translateX(-50%)", whiteSpace: "nowrap",
            color: bars[i].current ? "var(--accent)" : hot === i ? "var(--ink-value)" : "var(--ink-dim)" }}>{bars[i].current ? "now" : bars[i].label}</span>;
        })}
        {n ? <div onMouseMove={move} onMouseLeave={leave} style={{ position: "absolute", left: gutter + "px", right: rg + "px", top: 0, bottom: 0, cursor: "default" }} /> : null}
        {tb ? <BarTip b={tb} t={geo[hot].t} series={series} format={format} referenceLabel={referenceLabel} ov={ov} ovC={ovC} ovFmt={ovFmt} ovV={ov ? ov.values[hot] : null}
          side={cx(hot) < w / 2 ? { left: cx(hot) + bw / 2 + 8 + "px" } : { right: w - cx(hot) + bw / 2 + 8 + "px" }} /> : null}
      </div>
      {legend && series.length ? <div style={{ display: "flex", flexWrap: "wrap", gap: "4px 14px", paddingLeft: gutter + "px" }}>
        {series.map((s, si) => <span key={si} onMouseEnter={() => setHs(si)} onMouseLeave={() => setHs(null)} style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: hs === si ? "var(--ink-value)" : "var(--ink-2)", cursor: "default" }}>
          <span style={{ width: "8px", height: "8px", borderRadius: "1px", flexShrink: 0, ...seriesFill(s) }} />{s.name}
          {s.estimated ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-dim)" }}>est.</span> : null}
        </span>)}
        {ov ? <span onMouseEnter={() => setHs("ov")} onMouseLeave={() => setHs(null)} style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: hs === "ov" ? "var(--ink-value)" : "var(--ink-2)", cursor: "default" }}>
          <span style={{ position: "relative", width: "14px", height: "8px", display: "flex", alignItems: "center", flexShrink: 0 }}><span style={{ width: "14px", height: "2px", background: ovC }} /><span style={{ position: "absolute", left: "4px", top: "1px", width: "6px", height: "6px", borderRadius: "50%", background: ovC, boxShadow: "0 0 0 1px rgba(0,0,0,0.75)" }} /></span>
          {ov.label}<span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-dim)" }}>right axis</span></span> : null}
        {hasRef ? <span style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" }}><span style={{ width: "12px", height: "1px", background: DASH("var(--ink-value)") }} />{referenceLabel}</span> : null}
        {hasCur ? <span style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" }}><span style={{ width: "8px", height: "8px", borderRadius: "1px", background: "var(--ink-glyph)", backgroundImage: HATCH }} />current window</span> : null}
      </div> : null}
    </div>
  );
}

function OverlayLine({ ov, colour, n, cx, py, hot, total, w, opacity }) {
  const runs = []; let cur = [];
  ov.values.slice(0, n).forEach((v, i) => { if (v == null) { if (cur.length) runs.push(cur); cur = []; } else cur.push([+cx(i).toFixed(1), +py(v).toFixed(1), i]); });
  if (cur.length) runs.push(cur);
  return <svg width={w} height={total} style={{ position: "absolute", left: 0, top: 0, overflow: "visible", pointerEvents: "none" }} opacity={opacity}>
    {runs.filter(r => r.length > 1).map((r, k) => { const d = "M" + r.map(p => p[0] + "," + p[1]).join("L");
      return <React.Fragment key={k}><path d={d} {...LINE} stroke="rgba(0,0,0,0.6)" strokeWidth="3.5" /><path d={d} {...LINE} stroke={colour} strokeWidth="1.5" /></React.Fragment>; })}
    {runs.flat().map(([x, y, i]) => i === hot ? <g key={i}><circle cx={x} cy={y} r="4.5" fill="none" stroke="var(--ink-value)" strokeWidth="1" /><circle cx={x} cy={y} r="3.5" fill={colour} stroke="rgba(0,0,0,0.8)" strokeWidth="1" /></g>
      : <circle key={i} cx={x} cy={y} r="2.5" fill={colour} stroke="rgba(0,0,0,0.75)" strokeWidth="1" />)}
  </svg>;
}

function BarTip({ b, t, series, format, referenceLabel, side, ov, ovC, ovFmt, ovV }) {
  const row = { display: "flex", alignItems: "center", gap: "8px" };
  const val = { ...chartMono, marginLeft: "auto", paddingLeft: "14px", color: "var(--ink-value)" };
  return (
    <div style={{ ...chartTip, ...side, top: "0px", minWidth: "160px", display: "flex", flexDirection: "column", gap: "3px" }}>
      <div style={{ ...row, marginBottom: "2px" }}><span style={{ color: "var(--ink-max)", fontWeight: 500 }}>{b.long_label || b.longLabel || b.label}</span>
        {b.current ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--accent)", marginLeft: "auto" }}>running</span> : null}</div>
      {series.map((s, si) => ({ s, si })).reverse().map(({ s, si }) => {
        const v = (b.segments || [])[si] || 0;
        return <div key={si} style={{ ...row, opacity: v ? 1 : 0.5 }}><span style={{ width: "7px", height: "7px", borderRadius: "1px", ...seriesFill(s) }} />
          <span style={{ color: "var(--ink-2)" }}>{s.name}{s.estimated ? " (est.)" : ""}</span><span style={val}>{format(v)}</span></div>;
      })}
      <div style={{ height: "1px", margin: "2px -8px", background: "rgba(0,0,0,0.5)", boxShadow: "0 1px 0 rgba(255,255,255,0.06)" }} />
      <div style={row}><span style={{ color: "var(--ink-emph)" }}>Total</span><span style={{ ...val, color: "var(--ink-max)" }}>{format(t)}</span></div>
      {b.reference != null ? <div style={row}><span style={{ width: "10px", height: "1px", background: DASH("var(--ink-value)") }} /><span style={{ color: "var(--ink-2)" }}>{referenceLabel}</span>
        <span style={{ ...val, color: t > b.reference ? "var(--warn-meta)" : "var(--ink-value)" }}>{format(b.reference)} · {Math.round(t / b.reference * 100)}%</span></div> : null}
      {ov ? <div style={{ ...row, opacity: ovV == null ? 0.5 : 1 }}><span style={{ width: "10px", height: "2px", background: ovC }} /><span style={{ color: "var(--ink-2)" }}>{ov.label}</span>
        <span style={{ ...val, color: ovC }}>{ovV == null ? "—" : ovFmt(ovV)}</span></div> : null}
    </div>
  );
}
