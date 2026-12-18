import React from "react";
import { niceMax, useWidth, DASH, chartMono, chartTip, reduceColumns, lineRuns, LINE, timeTicks, timeLong } from "./chartKit.js";

// Multi-series line chart. Same frame as BarChart: thirds gridlines on a nice max, left gutter, x-label thinning
// anchored on the newest point, legend fade, side tooltip. x is index or a sorted f64 (time); values may be null (gap).
// Lines: 1.5px over a 3.5px dark halo, miter joins with bevel fallback (miter limit 4). Area: fade 24% -> 0 down to 0.
// time: x is epoch ms; labels snap to whole hours/days/weeks/months. current: running point (true = last) -> hollow dot, accent "now".
// Large series are reduced to a min + max per pixel column before drawing.
const XL = 16, PAD = 10, INS = 4;

export function LineChart({ x, series = [], labels, longLabels, xFormat = v => String(v), format = v => String(Math.round(v)), height = 190, hovered, onHover, legend = true,
  referenceY, referenceLabel = "limit", time = false, current, emptyLabel = "No data in this range", zeroLabel = "All values are zero" }) {
  const [ref, w] = useWidth();
  const uid = "lc" + React.useId().replace(/[^a-z0-9]/gi, "");
  const [own, setOwn] = React.useState(null);
  const [ptr, setPtr] = React.useState(false);
  const [hs, setHs] = React.useState(null);
  const hot = hovered !== undefined ? hovered : own;
  const setHot = i => { if (hovered === undefined) setOwn(i); if (onHover && i !== hot) onHover(i); };
  const n = Math.max(x ? x.length : 0, 0, ...series.map(s => (s.values || []).length));
  const xv = i => (x ? x[i] : i);
  let vmax = 0, any = false;
  series.forEach(s => (s.values || []).forEach(v => { if (v != null) { any = true; if (v > vmax) vmax = v; } }));
  const allZero = any && !(vmax > 0);
  const max = niceMax(Math.max(vmax, referenceY || 0));
  const ticks = [0, 1, 2, 3].map(k => ({ k, y: Math.round(height * k / 3), label: allZero ? (k ? "" : format(0)) : format(max * k / 3) }));
  const gutter = any ? Math.max(24, Math.max(...ticks.map(t => String(t.label).length)) * 6 + 8) : 0;
  const plotW = Math.max(0, w - gutter - INS * 2);
  const x0 = n ? xv(0) : 0, x1 = n ? xv(n - 1) : 1;
  const px = v => gutter + INS + (x1 > x0 ? (v - x0) / (x1 - x0) : 0.5) * plotW;
  const top = PAD, base = top + height;
  const py = v => base - Math.min(1, v / max) * height;
  const runs = React.useMemo(() => !w ? [] : series.map(s => lineRuns(reduceColumns(n, xv, s.values || [], px, Math.ceil(plotW)), px, py)),
    [series, x, w, max, gutter, height]);
  const maxLabels = Math.max(2, Math.floor(plotW / 64));
  const step = Math.max(1, Math.ceil(n / maxLabels));
  const lab = i => (labels ? labels[i] : xFormat(xv(i)));
  const tipLab = i => (longLabels ? longLabels[i] : labels ? labels[i] : time ? timeLong(xv(i), x1 - x0) : xFormat(xv(i)));
  const cur = current === true ? n - 1 : typeof current === "number" && current < n ? current : null;
  let xt = [];
  if (any && w) {
    if (time && !labels) xt = timeTicks(x0, x1, maxLabels).map(t => ({ p: px(t.x), label: t.label }));
    else for (let i = n - 1; i >= 0; i -= step) xt.unshift({ p: px(xv(i)), label: lab(i), i });
    if (cur != null) { const cp = px(xv(cur)); xt = xt.filter(t => t.i !== cur && Math.abs(t.p - cp) >= 44); xt.push({ p: cp, label: "now", i: cur, now: true }); }
  }
  const near = mx => {
    const t = x0 + (mx - gutter - INS) / (plotW || 1) * (x1 - x0);
    let lo = 0, hi = n - 1;
    while (hi - lo > 1) { const m = (lo + hi) >> 1; if (xv(m) < t) lo = m; else hi = m; }
    return Math.abs(xv(lo) - t) <= Math.abs(xv(hi) - t) ? lo : hi;
  };
  const move = e => { if (!n) return; const r = e.currentTarget.parentNode.getBoundingClientRect(); setPtr(true); setHot(near(e.clientX - r.left)); };
  const leave = () => { setPtr(false); setHot(null); };
  const caption = !any ? emptyLabel : allZero ? zeroLabel : null;
  const fade = si => (hs != null && hs !== si ? 0.25 : 1);
  const showTip = ptr && hot != null && hot < n;
  const gx = hot != null && hot < n ? px(xv(hot)) : null;
  const dotsOK = n <= plotW / 4;
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "8px", minWidth: 0 }}>
      <div ref={ref} style={{ position: "relative", height: top + height + XL + "px", userSelect: "none" }}>
        {ticks.map(t => <React.Fragment key={t.k}>
          <span style={{ position: "absolute", left: gutter + "px", right: 0, bottom: XL + t.y + "px", height: "1px", background: t.k ? "rgba(255,255,255,0.05)" : "rgba(255,255,255,0.14)", boxShadow: t.k ? "none" : "0 1px 0 rgba(0,0,0,0.5)" }} />
          {any && t.label !== "" ? <span style={{ ...chartMono, position: "absolute", left: 0, width: gutter - 6 + "px", textAlign: "right", bottom: XL + t.y - 6 + "px", lineHeight: "12px", color: "var(--ink-dim)" }}>{t.label}</span> : null}
        </React.Fragment>)}
        {caption ? <span style={{ position: "absolute", left: gutter + "px", right: 0, top: top + "px", height: height + "px", display: "flex", alignItems: "center", justifyContent: "center",
          fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{caption}</span> : null}
        {referenceY != null && any ? <>
          <span style={{ position: "absolute", left: gutter + "px", right: 0, top: Math.round(py(referenceY)) + "px", height: "1px", background: DASH("var(--ink-value)"), opacity: 0.7 }} />
          <span style={{ ...chartMono, fontSize: "var(--text-caption)", position: "absolute", right: "0px", top: Math.round(py(referenceY)) - 12 + "px", lineHeight: "10px", color: "var(--ink-value)", background: "var(--surface-app)", padding: "0 0 0 4px" }}>{referenceLabel} {format(referenceY)}</span>
        </> : null}
        {gx != null && ptr ? <span style={{ position: "absolute", left: Math.round(gx) + "px", top: top + "px", height: height + "px", width: "1px", background: "rgba(255,255,255,0.18)" }} /> : null}
        {w && any ? <svg width={w} height={top + height + XL} style={{ position: "absolute", left: 0, top: 0, overflow: "visible", pointerEvents: "none" }}>
          <defs>{series.map((s, si) => s.area ? <linearGradient key={si} id={uid + "g" + si} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={s.colour || s.color} stopOpacity={s.estimated ? 0.12 : 0.24} /><stop offset="1" stopColor={s.colour || s.color} stopOpacity="0" /></linearGradient> : null)}</defs>
          {series.map((s, si) => { const c = s.colour || s.color, rr = runs[si] || [], dash = s.estimated ? "4 3" : undefined;
            return <g key={si} opacity={fade(si)}>
              {s.area ? rr.filter(r => r.length > 1).map((r, k) => <path key={"a" + k} d={"M" + r[0][0] + "," + base + "L" + r.map(p => p.join(",")).join("L") + "L" + r[r.length - 1][0] + "," + base + "Z"} fill={"url(#" + uid + "g" + si + ")"} />) : null}
              {rr.filter(r => r.length > 1).map((r, k) => <React.Fragment key={"l" + k}>
                <path d={"M" + r.map(p => p.join(",")).join("L")} {...LINE} stroke="rgba(0,0,0,0.55)" strokeWidth="3.5" strokeDasharray={dash} />
                <path d={"M" + r.map(p => p.join(",")).join("L")} {...LINE} stroke={c} strokeWidth="1.5" strokeDasharray={dash} />
              </React.Fragment>)}
              {rr.filter(r => r.length === 1).map((r, k) => <circle key={"i" + k} cx={r[0][0]} cy={r[0][1]} r="2" fill={c} stroke="rgba(0,0,0,0.75)" strokeWidth="1" />)}
              {s.dots && dotsOK ? (s.values || []).map((v, i) => v == null ? null : <circle key={"d" + i} cx={px(xv(i))} cy={py(v)} r="2.5" fill={c} stroke="rgba(0,0,0,0.75)" strokeWidth="1" />) : null}
            </g>; })}
          {gx != null ? series.map((s, si) => { const v = (s.values || [])[hot]; return v == null ? null : <g key={"h" + si} opacity={fade(si)}>
            <circle cx={gx} cy={py(v)} r="4.5" fill="none" stroke="var(--ink-value)" strokeWidth="1" />
            <circle cx={gx} cy={py(v)} r="3.5" fill={s.colour || s.color} stroke="rgba(0,0,0,0.8)" strokeWidth="1" /></g>; }) : null}
          {cur != null && cur !== hot ? series.map((s, si) => { const v = (s.values || [])[cur]; return v == null ? null : <g key={"c" + si} opacity={fade(si)}>
            <circle cx={px(xv(cur))} cy={py(v)} r="4.5" fill="rgba(0,0,0,0.6)" />
            <circle cx={px(xv(cur))} cy={py(v)} r="3" fill="var(--surface-app)" stroke={s.colour || s.color} strokeWidth="1.5" /></g>; }) : null}
        </svg> : null}
        {cur != null && any ? <span style={{ position: "absolute", left: Math.round(px(xv(cur))) - 6 + "px", width: "12px", bottom: XL - 3 + "px", height: "2px", background: "var(--accent)", boxShadow: "0 0 4px var(--accent-glow)" }} /> : null}
        {xt.map((t, k) => {
          const c = t.p, edgeL = c - gutter < 28, edgeR = w - c < 28;
          return <span key={k} style={{ ...chartMono, fontSize: "var(--text-caption)", position: "absolute", bottom: 0, lineHeight: "12px", left: edgeR ? "auto" : (edgeL ? gutter : c) + "px",
            right: edgeR ? "0px" : "auto", transform: edgeL || edgeR ? "none" : "translateX(-50%)", whiteSpace: "nowrap", color: t.now ? "var(--accent)" : t.i != null && hot === t.i ? "var(--ink-value)" : "var(--ink-dim)" }}>{t.label}</span>;
        })}
        {n && any ? <div onMouseMove={move} onMouseLeave={leave} style={{ position: "absolute", left: gutter + "px", right: 0, top: 0, bottom: 0, cursor: "default" }} /> : null}
        {showTip ? <div style={{ ...chartTip, top: "0px", minWidth: "150px", display: "flex", flexDirection: "column", gap: "3px", ...(gx < w / 2 ? { left: gx + 10 + "px" } : { right: w - gx + 10 + "px" }) }}>
          <div style={{ display: "flex", alignItems: "center", gap: "8px", marginBottom: "2px" }}><span style={{ color: "var(--ink-max)", fontWeight: 500 }}>{tipLab(hot)}</span>
            {hot === cur ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--accent)", marginLeft: "auto" }}>running</span> : null}</div>
          {series.map((s, si) => ({ s, si })).reverse().map(({ s, si }) => { const v = (s.values || [])[hot];
            return <div key={si} style={{ display: "flex", alignItems: "center", gap: "8px", opacity: v == null ? 0.5 : 1 }}>
              <span style={{ width: "10px", height: "2px", flexShrink: 0, background: s.estimated ? DASH(s.colour || s.color) : s.colour || s.color }} />
              <span style={{ color: "var(--ink-2)" }}>{s.name}{s.estimated ? " (est.)" : ""}</span>
              <span style={{ ...chartMono, marginLeft: "auto", paddingLeft: "14px", color: "var(--ink-value)" }}>{v == null ? "—" : format(v)}</span></div>; })}
        </div> : null}
      </div>
      {legend && series.length ? <div style={{ display: "flex", flexWrap: "wrap", gap: "4px 14px", paddingLeft: gutter + "px" }}>
        {series.map((s, si) => <span key={si} onMouseEnter={() => setHs(si)} onMouseLeave={() => setHs(null)} style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: hs === si ? "var(--ink-value)" : "var(--ink-2)", cursor: "default" }}>
          <LineSwatch colour={s.colour || s.color} dashed={s.estimated} dot={s.dots} />{s.name}
          {s.estimated ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-dim)" }}>est.</span> : null}
        </span>)}
        {referenceY != null && any ? <span style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" }}><span style={{ width: "12px", height: "1px", background: DASH("var(--ink-value)") }} />{referenceLabel}</span> : null}
        {cur != null && any ? <span style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" }}><span style={{ width: "6px", height: "6px", borderRadius: "50%", boxShadow: "inset 0 0 0 1.5px var(--ink-glyph)" }} />current window · provisional</span> : null}
      </div> : null}
    </div>
  );
}

export function LineSwatch({ colour, dashed, dot }) {
  return <span style={{ position: "relative", width: "14px", height: "8px", flexShrink: 0, display: "flex", alignItems: "center" }}>
    <span style={{ width: "14px", height: "2px", background: dashed ? DASH(colour) : colour }} />
    {dot ? <span style={{ position: "absolute", left: "4px", top: "1px", width: "6px", height: "6px", borderRadius: "50%", background: colour, boxShadow: "0 0 0 1px rgba(0,0,0,0.75)" }} /> : null}
  </span>;
}
