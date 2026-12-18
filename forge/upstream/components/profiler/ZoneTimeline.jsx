import React from "react";
import { useWidth, chartMono, chartTip } from "../data/chartKit.js";
import { fmtMs, zoneSlot, readTokens, niceStep, frameTone } from "./profKit.js";

// Tracy-style zone timeline, drawn on one canvas. Ruler (absolute first tick, then +offsets) over a frame row
// (alternating bands, budget-toned 2px foot, "#id · ms" when it fits). One lane per thread: header row + one row per depth.
// Zones: hashed dark fill, 1px top light, label "name  1.24 ms" clipped to the box. Runs of sub-2px zones merge into one grey block.
// Wheel zooms at the cursor, trackpad x / shift-wheel pans, drag pans, shift-drag measures, click selects, double-click fits a zone,
// click a frame in the ruler to fit it, click a lane header to collapse it to depth 0.
const TICK = 16, FROW = 16, RULER = TICK + FROW, HEAD = 18, LGAP = 2;

export function ZoneTimeline({ threads = [], frames = [], view, defaultView, onViewChange, selected, onSelect, laneHeight = 18, budget = 1000 / 60, firstId = 0, minSpan = 1e-4 }) {
  const [ref, w] = useWidth();
  const cv = React.useRef(null), host = React.useRef(null);
  const [tok, setTok] = React.useState(null);
  const ext = React.useMemo(() => {
    let a = Infinity, b = -Infinity;
    frames.forEach(f => { if (f.start < a) a = f.start; if (f.end > b) b = f.end; });
    threads.forEach(t => t.zones.forEach(z => { if (z.start < a) a = z.start; if (z.end > b) b = z.end; }));
    return isFinite(a) ? [a, b] : [0, 1];
  }, [threads, frames]);
  const [ownView, setOwnView] = React.useState(() => defaultView || { start: ext[0], end: ext[1] });
  const v = view || ownView;
  const [ownSel, setOwnSel] = React.useState(null);
  const sel = selected !== undefined ? selected : ownSel;
  const [hov, setHov] = React.useState(null);
  const [measure, setMeasure] = React.useState(null);
  const [collapsed, setCollapsed] = React.useState({});
  const idx = React.useMemo(() => threads.map(t => {
    const by = [];
    t.zones.forEach(z => { (by[z.depth] = by[z.depth] || []).push(z); });
    for (let d = 0; d < by.length; d++) by[d] = (by[d] || []).sort((a, b) => a.start - b.start);
    return by;
  }), [threads]);
  const owner = React.useMemo(() => { const m = new Map(); threads.forEach((t, i) => t.zones.forEach(z => m.set(z, i))); return m; }, [threads]);
  const lanes = React.useMemo(() => {
    let y = RULER; const out = [];
    threads.forEach((t, i) => { const rows = collapsed[t.id ?? t.name] ? Math.min(1, idx[i].length) : idx[i].length;
      out.push({ t, i, y, rows, h: HEAD + rows * laneHeight + LGAP }); y += HEAD + rows * laneHeight + LGAP; });
    return { out, H: y };
  }, [threads, idx, collapsed, laneHeight]);
  const st = React.useRef({}); st.current = { v, w, ext, lanes, idx };
  const setView = nv => {
    const { ext } = st.current, full = ext[1] - ext[0];
    const span = Math.max(minSpan, Math.min(full, nv.end - nv.start));
    const s = Math.max(ext[0], Math.min(ext[1] - span, nv.start)), r = { start: s, end: s + span };
    if (!view) setOwnView(r); onViewChange && onViewChange(r);
  };
  const svRef = React.useRef(setView); svRef.current = setView;
  const select = (z, t) => { if (selected === undefined) setOwnSel(z); onSelect && onSelect(z, t); };
  const firstAt = (arr, t) => { let lo = 0, hi = arr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (arr[m].end < t) lo = m + 1; else hi = m; } return lo; };
  const hit = (mx, my) => {
    const { v, w, lanes, idx } = st.current, k = w / (v.end - v.start), t = v.start + mx / k, tol = 2 / k;
    const L = lanes.out.find(l => my >= l.y && my < l.y + l.h); if (!L) return null;
    if (my < L.y + HEAD) return { header: L };
    const d = Math.floor((my - L.y - HEAD) / laneHeight); if (d >= L.rows) return null;
    const arr = idx[L.i][d] || []; let best = null, bd = Infinity;
    for (let j = firstAt(arr, t - tol); j < arr.length && arr[j].start <= t + tol; j++) {
      const z = arr[j], dd = t < z.start ? z.start - t : t > z.end ? t - z.end : 0;
      if (dd < bd) { bd = dd; best = z; }
    }
    return best ? { zone: best, lane: L } : null;
  };
  const selfTime = (z, L) => { const ch = idx[L.i][z.depth + 1] || []; let s = z.end - z.start;
    for (let j = firstAt(ch, z.start); j < ch.length && ch[j].start < z.end; j++) s -= Math.min(z.end, ch[j].end) - Math.max(z.start, ch[j].start); return Math.max(0, s); };
  const frameOf = t => { let lo = 0, hi = frames.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (frames[m].start <= t) lo = m; else hi = m - 1; } return frames[lo] && t <= frames[lo].end ? lo : -1; };

  React.useLayoutEffect(() => { if (host.current && w) setTok(readTokens(host.current)); }, [w > 0]);
  React.useEffect(() => {
    const el = host.current; if (!el) return;
    const wh = e => { e.preventDefault(); const { v, w } = st.current, r = el.getBoundingClientRect(), mx = e.clientX - r.left, span = v.end - v.start;
      const unit = e.deltaMode === 1 ? 16 : 1, dx = (e.shiftKey ? e.deltaY : e.deltaX) * unit, dy = e.shiftKey ? 0 : e.deltaY * unit;
      if (Math.abs(dx) > Math.abs(dy)) { const d = dx / w * span; svRef.current({ start: v.start + d, end: v.end + d }); return; }
      const ns = span * Math.exp(dy * 0.0016), t = v.start + mx / w * span;
      svRef.current({ start: t - mx / w * ns, end: t - mx / w * ns + ns }); };
    el.addEventListener("wheel", wh, { passive: false });
    return () => el.removeEventListener("wheel", wh);
  }, []);

  React.useEffect(() => {
    const c = cv.current; if (!c || !w || !tok) return;
    const T = tok, H = lanes.H, dpr = window.devicePixelRatio || 1;
    c.width = Math.round(w * dpr); c.height = Math.round(H * dpr); c.style.width = w + "px"; c.style.height = H + "px";
    const ctx = c.getContext("2d"); ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.clearRect(0, 0, w, H);
    const span = v.end - v.start, k = w / span, X = t => (t - v.start) * k;
    const sans = "11px " + T.fontSans, mono = "10px " + T.fontMono, monoS = "9px " + T.fontMono;
    ctx.textBaseline = "middle";
    // lanes
    lanes.out.forEach((L, i) => { ctx.fillStyle = i % 2 ? T.profLaneAlt : T.profLane; ctx.fillRect(0, L.y, w, L.h);
      ctx.fillStyle = T.profLaneHeader; ctx.fillRect(0, L.y, w, HEAD); ctx.fillStyle = "rgba(0,0,0,0.6)"; ctx.fillRect(0, L.y + L.h - 1, w, 1); });
    // grid + ruler
    const step = niceStep(90 / k), t0 = Math.ceil(v.start / step) * step;
    ctx.fillStyle = T.profRuler; ctx.fillRect(0, 0, w, RULER);
    ctx.fillStyle = "rgba(0,0,0,0.7)"; ctx.fillRect(0, RULER - 1, w, 1);
    for (let t = Math.ceil(v.start / (step / 5)) * (step / 5); t <= v.end; t += step / 5) { const x = Math.round(X(t)) + 0.5; ctx.fillStyle = "rgba(255,255,255,0.14)"; ctx.fillRect(x, TICK - 4, 1, 4); }
    ctx.font = mono;
    for (let t = t0, j = 0; t <= v.end; t += step, j++) {
      const x = Math.round(X(t)) + 0.5;
      ctx.fillStyle = T.profGrid; ctx.fillRect(x, RULER, 1, H - RULER);
      ctx.fillStyle = "rgba(255,255,255,0.3)"; ctx.fillRect(x, TICK - 8, 1, 8);
      const rel = t - ext[0], dec = Math.max(0, Math.min(9, Math.ceil(-Math.log10(step / 1000))));
      ctx.fillStyle = j ? T.inkDim : T.ink2;
      ctx.fillText(j ? "+" + fmtMs(t - t0) : (rel / 1000).toFixed(dec) + " s", x + 4, TICK / 2);
    }
    // frames
    const fi = Math.max(0, frameOf(v.start)); ctx.font = monoS;
    for (let i = fi; i < frames.length && frames[i].start <= v.end; i++) {
      const f = frames[i], x0 = X(f.start), x1 = X(f.end), d = f.end - f.start;
      ctx.fillStyle = (firstId + i) % 2 ? "rgba(255,255,255,0.03)" : "rgba(255,255,255,0.055)"; ctx.fillRect(x0, TICK, x1 - x0, FROW - 1);
      ctx.fillStyle = T[d <= budget ? "profFrameOk" : d <= budget * 2 ? "profFrameWarn" : "profFrameBad"]; ctx.fillRect(x0, RULER - 3, x1 - x0, 2);
      ctx.fillStyle = T.profFrameLine; ctx.fillRect(Math.round(x0), TICK, 1, H - TICK);
      const full = "#" + (firstId + i) + " · " + fmtMs(d), short = "#" + (firstId + i), wd = x1 - x0;
      const lab = ctx.measureText(full).width + 10 < wd ? full : ctx.measureText(short).width + 10 < wd ? short : null;
      if (lab) { const cx = Math.max(Math.max(0, x0) + ctx.measureText(lab).width / 2 + 5, Math.min(Math.min(w, x1) - ctx.measureText(lab).width / 2 - 5, (x0 + x1) / 2));
        ctx.fillStyle = T.ink2; ctx.textAlign = "center"; ctx.fillText(lab, cx, TICK + (FROW - 3) / 2); ctx.textAlign = "left"; }
    }
    // lane headers
    lanes.out.forEach(L => { const c0 = collapsed[L.t.id ?? L.t.name], y = L.y + HEAD / 2;
      ctx.fillStyle = T.inkDim; ctx.beginPath();
      if (c0) { ctx.moveTo(8, y - 4); ctx.lineTo(12, y); ctx.lineTo(8, y + 4); } else { ctx.moveTo(6, y - 2); ctx.lineTo(14, y - 2); ctx.lineTo(10, y + 2); }
      ctx.fill(); ctx.font = sans; ctx.fillStyle = T.inkRow; ctx.fillText(L.t.name, 20, y);
      const nw = ctx.measureText(L.t.name).width; ctx.font = mono; ctx.fillStyle = T.inkDim;
      ctx.fillText(L.t.zones.length.toLocaleString("en") + " zones" + (L.t.note ? " · " + L.t.note : ""), 30 + nw, y); });
    // zones
    lanes.out.forEach(L => {
      for (let d = 0; d < L.rows; d++) {
        const arr = idx[L.i][d] || [], y = L.y + HEAD + d * laneHeight, h = laneHeight - 1;
        let run = null;
        const flush = () => { if (!run) return; ctx.fillStyle = T.profZoneMerged; ctx.fillRect(run.a, y, Math.max(1, run.b - run.a), h);
          ctx.fillStyle = "rgba(255,255,255,0.07)"; ctx.fillRect(run.a, y, Math.max(1, run.b - run.a), 1); run = null; };
        for (let j = firstAt(arr, v.start); j < arr.length && arr[j].start <= v.end; j++) {
          const z = arr[j], x0 = X(z.start), x1 = X(z.end), zw = x1 - x0;
          if (zw < 2) { if (run && x0 - run.b < 2) run.b = Math.max(run.b, x1, run.a + 1); else { flush(); run = { a: x0, b: Math.max(x1, x0 + 1) }; } continue; }
          flush();
          const cx0 = Math.max(-2, x0), cx1 = Math.min(w + 2, x1);
          ctx.fillStyle = z.wait ? T.profZoneWait : z.colour || T.zones[zoneSlot(z.name)];
          ctx.fillRect(cx0, y, cx1 - cx0, h);
          ctx.fillStyle = "rgba(255,255,255,0.12)"; ctx.fillRect(cx0, y, cx1 - cx0, 1);
          ctx.fillStyle = "rgba(0,0,0,0.45)"; ctx.fillRect(Math.round(x1) - 1, y, 1, h);
          if (zw > 18) {
            const lx = Math.max(x0, 0) + 4, room = Math.min(x1, w) - lx - 4; if (room < 10) continue;
            ctx.save(); ctx.beginPath(); ctx.rect(lx, y, room, h); ctx.clip();
            ctx.font = sans; const nwid = ctx.measureText(z.name).width, ds = fmtMs(z.end - z.start); ctx.font = mono; const dwid = ctx.measureText(ds).width;
            ctx.font = sans; ctx.fillStyle = z.wait ? T.profZoneInkDim : T.profZoneInk;
            if (nwid <= room) { ctx.fillText(z.name, lx, y + h / 2 + 0.5); if (nwid + dwid + 8 <= room) { ctx.font = mono; ctx.fillStyle = T.profZoneInkDim; ctx.fillText(ds, lx + nwid + 6, y + h / 2 + 0.5); } }
            else { let s = z.name; while (s.length > 1 && ctx.measureText(s + "…").width > room) s = s.slice(0, -1); if (s.length > 1) ctx.fillText(s + "…", lx, y + h / 2 + 0.5); }
            ctx.restore();
          }
        }
        flush();
      }
    });
    // outlines
    const outline = (z, col, lw, glow) => { const L = lanes.out[owner.get(z)];
      if (!L || z.depth >= L.rows) return; const y = L.y + HEAD + z.depth * laneHeight, x0 = Math.max(-2, X(z.start)), x1 = Math.min(w + 2, Math.max(X(z.end), X(z.start) + 2));
      ctx.save(); if (glow) { ctx.shadowColor = T.accentGlow; ctx.shadowBlur = 6; } ctx.strokeStyle = col; ctx.lineWidth = lw; ctx.strokeRect(x0 + lw / 2, y + lw / 2, x1 - x0 - lw, laneHeight - 1 - lw); ctx.restore(); };
    if (hov && hov.zone && hov.zone !== sel) outline(hov.zone, "rgba(255,255,255,0.7)", 1);
    if (sel) {
      outline(sel, T.accent, 1.5, true);
      const a = X(sel.start), b = Math.max(X(sel.end), a + 1);
      ctx.fillStyle = T.accent; ctx.fillRect(a, RULER - 3, b - a, 2);
    }
    if (measure) {
      const a = X(Math.min(measure.a, measure.b)), b = X(Math.max(measure.a, measure.b));
      ctx.fillStyle = T.accentWash; ctx.fillRect(a, RULER, b - a, H - RULER);
      ctx.fillStyle = T.accent; ctx.fillRect(Math.round(a), RULER, 1, H - RULER); ctx.fillRect(Math.round(b), RULER, 1, H - RULER);
      const lab = fmtMs(Math.abs(measure.b - measure.a)); ctx.font = mono; const lw = ctx.measureText(lab).width + 10, cx = Math.max(0, Math.min(w - lw, (a + b) / 2 - lw / 2));
      ctx.fillStyle = T.accent; ctx.fillRect(cx, RULER + 3, lw, 14); ctx.fillStyle = "#041418"; ctx.fillText(lab, cx + 5, RULER + 10);
    }
  }, [tok, w, v.start, v.end, lanes, idx, hov, sel, measure, frames, budget, collapsed]);

  const down = e => {
    if (e.button !== 0) return;
    const r = host.current.getBoundingClientRect(), x0 = e.clientX - r.left, y0 = e.clientY - r.top, v0 = st.current.v, k = st.current.w / (v0.end - v0.start);
    const shift = e.shiftKey, ta = v0.start + x0 / k; let moved = false;
    const mv = ev => { const dx = ev.clientX - r.left - x0; if (Math.abs(dx) > 3) moved = true; if (!moved) return;
      if (shift) setMeasure({ a: ta, b: v0.start + (ev.clientX - r.left) / k }); else svRef.current({ start: v0.start - dx / k, end: v0.end - dx / k }); };
    const up = ev => { window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up);
      if (moved) return;
      if (y0 < RULER) { const fi = frameOf(ta); if (y0 >= TICK && fi >= 0) svRef.current({ start: frames[fi].start, end: frames[fi].end }); return; }
      const h = hit(x0, y0); setMeasure(null);
      if (h && h.header) { const id = h.header.t.id ?? h.header.t.name; setCollapsed(c => ({ ...c, [id]: !c[id] })); return; }
      select(h && h.zone ? h.zone : null, h && h.lane ? h.lane.t : null); };
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
  };
  const move = e => { const r = host.current.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top, h = y >= RULER ? hit(x, y) : null;
    setHov(h && h.zone ? { zone: h.zone, lane: h.lane, x, y } : y < RULER && y >= TICK ? { frame: frameOf(v.start + x / (w / (v.end - v.start))), x, y } : null); };
  const dbl = e => { const r = host.current.getBoundingClientRect(), h = hit(e.clientX - r.left, e.clientY - r.top);
    if (h && h.zone) { const z = h.zone, p = Math.max((z.end - z.start) * 0.08, minSpan); setView({ start: z.start - p, end: z.end + p }); } };
  let tip = null;
  if (hov && hov.zone) {
    const z = hov.zone, d = z.end - z.start, fi = frameOf(z.start), fd = fi >= 0 ? frames[fi].end - frames[fi].start : 0;
    tip = { x: hov.x, y: hov.y, head: z.name, rows: [["Time", fmtMs(d)], ["Self", fmtMs(selfTime(z, hov.lane))], fd ? ["Of frame", (d / fd * 100).toFixed(1) + "%"] : null, ["Thread", hov.lane.t.name]].filter(Boolean), src: z.src };
  } else if (hov && hov.frame >= 0) {
    const f = frames[hov.frame], d = f.end - f.start;
    tip = { x: hov.x, y: hov.y, head: "Frame " + (firstId + hov.frame), tone: frameTone(d, budget), rows: [["Time", fmtMs(d)], ["Rate", (1000 / d).toFixed(1) + " fps"]], src: "Click to fit frame" };
  }
  return (
    <div ref={ref} style={{ position: "relative", minWidth: 0, borderRadius: "var(--radius)", overflow: "hidden", boxShadow: "0 0 0 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.04)", background: "var(--prof-well)" }}>
      <div ref={host} onMouseDown={down} onMouseMove={move} onMouseLeave={() => setHov(null)} onDoubleClick={dbl}
        style={{ position: "relative", height: lanes.H + "px", cursor: hov && hov.zone ? "pointer" : "grab", userSelect: "none" }}>
        <canvas ref={cv} style={{ position: "absolute", left: 0, top: 0, display: "block" }} />
      </div>
      {tip ? <div style={{ ...chartTip, top: Math.min(lanes.H - 90, tip.y + 14) + "px", minWidth: "170px", maxWidth: "320px", whiteSpace: "normal", display: "flex", flexDirection: "column", gap: "3px",
        ...(tip.x < w / 2 ? { left: tip.x + 14 + "px" } : { right: w - tip.x + 14 + "px" }) }}>
        <div style={{ color: tip.tone || "var(--ink-max)", fontWeight: 500, marginBottom: "2px", overflowWrap: "anywhere" }}>{tip.head}</div>
        {tip.rows.map(([a, b]) => <div key={a} style={{ display: "flex", gap: "12px" }}><span style={{ color: "var(--ink-2)" }}>{a}</span><span style={{ ...chartMono, marginLeft: "auto", color: "var(--ink-value)" }}>{b}</span></div>)}
        {tip.src ? <div style={{ ...chartMono, color: "var(--ink-dim)", marginTop: "2px" }}>{tip.src}</div> : null}
      </div> : null}
    </div>
  );
}
