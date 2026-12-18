import React from "react";
import { Key } from "../keys/Key.jsx";
import { NumberField } from "../forms/NumberField.jsx";
import { useFocusRing, ringStyle } from "../layout/focus.js";

const ROW = 20, RULER = 24, LPAD = 10, STEPS = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000];
const LABEL_BG = "#13171a", LABEL_BG_GROUP = "#171b1f";
const pad = n => String(n).padStart(2, "0");
export const timecode = (f, fps) => { const s = Math.floor(f / fps); return pad(Math.floor(s / 60)) + ":" + pad(s % 60) + ":" + pad(f % fps); };
const kid = (tr, t) => tr + ":" + t;
const split = s => { const i = s.lastIndexOf(":"); return { tr: s.slice(0, i), t: +s.slice(i + 1) }; };

function KeyShape({ interp, sel, dim }) {
  const fill = sel ? "var(--accent-tick)" : dim ? "var(--ink-caption)" : "var(--ink-cell)";
  const base = { boxSizing: "border-box", background: fill, border: "1px solid " + (sel ? "var(--accent-latch-shade)" : "rgba(0,0,0,0.8)"),
    boxShadow: sel ? "0 0 6px var(--accent-glow)" : "inset 0 1px 0 rgba(255,255,255,0.35)" };
  if (interp === "hold") return <span style={{ ...base, width: "7px", height: "7px", borderRadius: "1px" }}></span>;
  if (interp === "linear") return <span style={{ ...base, width: "8px", height: "8px", borderRadius: "50%" }}></span>;
  return <span style={{ ...base, width: "7px", height: "7px", transform: "rotate(45deg)", borderRadius: "1px" }}></span>;
}

// Keyframe dope sheet for a bottom dock: transport · ruler with playhead, range and markers · one lane per track.
// tracks = [{ id, label, depth?, group?, color?, muted?, locked?, keys?: [{ t, interp?: "ease"|"linear"|"hold" }] }]
// Group rows summarise the keys of the deeper rows under them. Controlled tracks; frame/playing may be controlled or not.
export function Timeline({ tracks = [], onChange, length = 240, fps = 24, frame: frameP, onFrame, playing: playP, onPlay, range, onRange, loop: loop0 = true,
  markers = [], onMarkers, height, headerWidth = 176, zoom: zoom0 = 6 }) {
  const [frameS, setFrameS] = React.useState(0);
  const frame = frameP ?? frameS;
  const setFrame = f => { f = Math.max(0, Math.min(length, Math.round(f))); setFrameS(f); onFrame && onFrame(f); };
  const setFrameR = React.useRef(setFrame); setFrameR.current = setFrame;
  const [playS, setPlayS] = React.useState(false);
  const playing = playP ?? playS;
  const setPlaying = p => { setPlayS(p); onPlay && onPlay(p); };
  const setPlayR = React.useRef(setPlaying); setPlayR.current = setPlaying;
  const [loop, setLoop] = React.useState(loop0);
  const [ppf, setPpf] = React.useState(zoom0);
  const [sel, setSel] = React.useState(() => new Set());
  const [df, setDf] = React.useState(0);
  const [marq, setMarq] = React.useState(null);
  const [collapsed, setCollapsed] = React.useState({});
  const [hov, setHov] = React.useState(null);
  const [view, setView] = React.useState({ sl: 0, vw: 800 });
  const [mSel, setMSel] = React.useState(null);
  const [mDrag, setMDrag] = React.useState(null);
  const [mEdit, setMEdit] = React.useState(null);
  const [ring, fp] = useFocusRing();
  const box = React.useRef(null), content = React.useRef(null), lane0 = React.useRef(null), pendingScroll = React.useRef(null), fr = React.useRef(frame);
  fr.current = frame;
  const lo = range ? range[0] : 0, hi = range ? range[1] : length;
  // Frame t is a cell [X(t), X(t+1)); keys sit at its centre Xc(t), grid lines on its edges.
  const W = LPAD * 2 + (length + 1) * ppf, X = t => LPAD + t * ppf, Xc = t => LPAD + (t + 0.5) * ppf;

  const rows = React.useMemo(() => {
    const out = []; let hideBelow = Infinity;
    tracks.forEach((tr, i) => {
      const d = tr.depth || 0;
      if (d > hideBelow) return; hideBelow = Infinity;
      let kids = null, keys = tr.keys || [];
      if (tr.group) {
        kids = []; const ts = new Map();
        for (let j = i + 1; j < tracks.length && (tracks[j].depth || 0) > d; j++) { if (tracks[j].group) continue; kids.push(tracks[j]); (tracks[j].keys || []).forEach(k => ts.set(k.t, true)); }
        if (!tr.keys) keys = [...ts.keys()].sort((a, b) => a - b).map(t => ({ t }));
      }
      out.push({ ...tr, d, keys, kids, summary: !!tr.group && !tr.keys });
      if (tr.group && collapsed[tr.id]) hideBelow = d;
    });
    return out;
  }, [tracks, collapsed]);
  const locked = React.useMemo(() => new Set(tracks.filter(t => t.locked).map(t => t.id)), [tracks]);
  const allTimes = React.useMemo(() => [...new Set(tracks.flatMap(t => (t.keys || []).map(k => k.t)))].sort((a, b) => a - b), [tracks]);
  const selCount = [...sel].length;

  // playback
  React.useEffect(() => {
    if (!playing) return;
    let raf, t0 = performance.now(), f0 = fr.current >= hi ? lo : fr.current;
    const tick = now => {
      let f = f0 + Math.floor((now - t0) / 1000 * fps);
      if (f > hi) { if (loop) { t0 = now; f0 = lo; f = lo; } else { setFrameR.current(hi); setPlayR.current(false); return; } }
      if (f !== fr.current) setFrameR.current(f);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [playing, loop, lo, hi, fps]);

  // keep the playhead in view
  React.useEffect(() => {
    const b = box.current; if (!b) return;
    const vw = b.clientWidth - headerWidth; if (vw <= 0) return;
    const x = X(frame), left = b.scrollLeft, right = left + vw;
    if (x > right - 24) b.scrollLeft = Math.max(0, x - (playing ? 40 : Math.max(40, vw - 60)));
    else if (x < left + 8) b.scrollLeft = Math.max(0, x - 40);
  }, [frame, view.vw > 0]);

  const measure = () => { const b = box.current; b && setView({ sl: b.scrollLeft, vw: b.clientWidth - headerWidth }); };
  React.useLayoutEffect(() => {
    const b = box.current; if (!b) return;
    if (pendingScroll.current != null) { b.scrollLeft = pendingScroll.current; pendingScroll.current = null; }
    measure();
  }, [ppf]);
  React.useEffect(() => { const ro = new ResizeObserver(measure); box.current && ro.observe(box.current); return () => ro.disconnect(); }, []);

  const frameAt = e => (e.clientX - lane0.current.getBoundingClientRect().left - LPAD) / ppf;
  const zoomTo = (next, anchorClientX) => {
    next = Math.max(0.5, Math.min(40, next));
    const b = box.current, r = b.getBoundingClientRect();
    const ax = anchorClientX == null ? b.clientWidth / 2 + headerWidth / 2 : anchorClientX - r.left;
    const fa = (b.scrollLeft + ax - headerWidth - LPAD) / ppf;
    pendingScroll.current = Math.max(0, LPAD + fa * next - (ax - headerWidth));
    setPpf(next);
  };
  const fit = () => { const b = box.current; const n = Math.max(0.5, Math.min(40, (b.clientWidth - headerWidth - LPAD * 2) / (hi - lo + 1))); pendingScroll.current = lo * n; setPpf(n); };
  React.useEffect(() => {
    const b = box.current; if (!b) return;
    const w = e => { if (!(e.ctrlKey || e.metaKey)) return; e.preventDefault(); zoomTo(ppf * (e.deltaY < 0 ? 1.15 : 1 / 1.15), e.clientX); };
    b.addEventListener("wheel", w, { passive: false });
    return () => b.removeEventListener("wheel", w);
  }, [ppf]);

  // editing
  const edit = fn => onChange && onChange(tracks.map(tr => locked.has(tr.id) || !tr.keys ? tr : fn(tr)));
  const commitMove = (ids, d) => {
    const by = {}; ids.forEach(s => { const k = split(s); if (!locked.has(k.tr)) (by[k.tr] = by[k.tr] || new Set()).add(k.t); });
    edit(tr => {
      const ss = by[tr.id]; if (!ss) return tr;
      const moved = tr.keys.filter(k => ss.has(k.t)).map(k => ({ ...k, t: k.t + d })), land = new Set(moved.map(k => k.t));
      return { ...tr, keys: [...tr.keys.filter(k => !ss.has(k.t) && !land.has(k.t)), ...moved].sort((a, b) => a.t - b.t) };
    });
    setSel(new Set([...ids].map(s => { const k = split(s); return locked.has(k.tr) ? s : kid(k.tr, k.t + d); })));
  };
  const del = () => {
    if (!selCount) return;
    const by = {}; sel.forEach(s => { const k = split(s); (by[k.tr] = by[k.tr] || new Set()).add(k.t); });
    edit(tr => by[tr.id] ? { ...tr, keys: tr.keys.filter(k => !by[tr.id].has(k.t)) } : tr);
    setSel(new Set([...sel].filter(s => locked.has(split(s).tr))));
  };
  const setTrack = (id, patch) => onChange && onChange(tracks.map(t => t.id === id ? { ...t, ...patch } : t));

  const keyDown = (e, row, t) => {
    if (e.button !== 0) return;
    e.stopPropagation(); e.preventDefault(); box.current.focus({ preventScroll: true }); setMSel(null);
    const ids = row.summary ? row.kids.filter(k => (k.keys || []).some(x => x.t === t)).map(k => kid(k.id, t)) : [kid(row.id, t)];
    const allIn = ids.every(i => sel.has(i));
    let next = sel;
    if (e.shiftKey || e.ctrlKey || e.metaKey) { next = new Set(sel); ids.forEach(i => allIn ? next.delete(i) : next.add(i)); }
    else if (!allIn) next = new Set(ids);
    setSel(next);
    const movable = [...next].map(split).filter(k => !locked.has(k.tr));
    if (!movable.length || (e.shiftKey && allIn)) return;
    const minT = Math.min(...movable.map(k => k.t)), maxT = Math.max(...movable.map(k => k.t)), x0 = e.clientX;
    let d = 0;
    const move = ev => { d = Math.max(-minT, Math.min(length - maxT, Math.round((ev.clientX - x0) / ppf))); setDf(d); };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); setDf(0); if (d) commitMove(next, d); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };

  const laneDown = e => {
    if (e.button !== 0) return;
    box.current.focus({ preventScroll: true }); setMSel(null);
    const r = content.current.getBoundingClientRect(), add = e.shiftKey || e.ctrlKey || e.metaKey, base = add ? new Set(sel) : new Set();
    const p0 = { x: e.clientX - r.left, y: e.clientY - r.top };
    const hit = m => {
      const x0 = Math.min(m.x0, m.x1), x1 = Math.max(m.x0, m.x1), y0 = Math.min(m.y0, m.y1), y1 = Math.max(m.y0, m.y1), out = new Set(base);
      rows.forEach((row, i) => {
        const cy = RULER + i * ROW + ROW / 2; if (cy < y0 || cy > y1) return;
        row.keys.forEach(k => { const cx = headerWidth + Xc(k.t); if (cx < x0 || cx > x1) return; if (row.summary) row.kids.forEach(c => (c.keys || []).some(x => x.t === k.t) && out.add(kid(c.id, k.t))); else out.add(kid(row.id, k.t)); });
      });
      return out;
    };
    let m = null;
    const move = ev => { const r2 = content.current.getBoundingClientRect(); m = { x0: p0.x, y0: p0.y, x1: ev.clientX - r2.left, y1: ev.clientY - r2.top }; setMarq(m); setSel(hit(m)); };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); setMarq(null); if (!m) setSel(base); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };
  const laneDbl = (e, row) => {
    if (row.summary || row.locked || !row.keys) return;
    const t = Math.max(0, Math.min(length, Math.floor(frameAt(e))));
    if (!row.keys.some(k => k.t === t)) setTrack(row.id, { keys: [...row.keys, { t }].sort((a, b) => a.t - b.t) });
    setSel(new Set([kid(row.id, t)]));
  };

  const [scrubbing, setScrubbing] = React.useState(false);
  const rulerDown = e => {
    if (e.button !== 0) return;
    e.preventDefault(); box.current.focus({ preventScroll: true }); setMSel(null);
    setScrubbing(true); setFrame(Math.floor(frameAt(e)));
    const move = ev => setFrameR.current(Math.floor(frameAt(ev)));
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); setScrubbing(false); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };
  const rangeDown = (e, edge) => {
    e.stopPropagation(); e.preventDefault();
    const move = ev => { const f = Math.max(0, Math.min(length, Math.floor(frameAt(ev)))); onRange(edge === 0 ? [Math.min(f, hi - 1), hi] : [lo, Math.max(f, lo + 1)]); };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };

  const prevKey = () => { const t = [...allTimes].reverse().find(t => t < frame); setFrame(t ?? lo); };
  // Markers: M adds one at the playhead and opens its name; drag a flag to move it (snaps to frames); click jumps there; double-click renames; Delete removes the selected one.
  const markerDown = (e, i) => {
    if (e.button !== 0) return;
    e.stopPropagation(); e.preventDefault(); box.current.focus({ preventScroll: true });
    setMSel(i); setSel(new Set());
    const m = markers[i], x0 = e.clientX; let t = m.t, moved = false;
    const move = ev => { if (!onMarkers) return; const d = Math.round((ev.clientX - x0) / ppf); if (d) moved = true; t = Math.max(0, Math.min(length, m.t + d)); setMDrag({ i, t }); };
    const up = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", up); setMDrag(null); if (moved && t !== m.t) onMarkers(markers.map((x, j) => j === i ? { ...x, t } : x)); else if (!moved) setFrame(m.t); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", up);
  };
  const addMarker = () => {
    if (!onMarkers) return;
    const at = markers.findIndex(m => m.t === frame);
    if (at >= 0) { setMSel(at); setMEdit({ i: at, text: markers[at].label }); return; }
    const label = "Marker " + (markers.length + 1);
    onMarkers([...markers, { t: frame, label }]); setMSel(markers.length); setMEdit({ i: markers.length, text: label }); setSel(new Set());
  };
  const commitName = () => { if (!mEdit) return; const v = mEdit.text.trim(); if (v && onMarkers) onMarkers(markers.map((x, j) => j === mEdit.i ? { ...x, label: v } : x)); setMEdit(null); box.current && box.current.focus({ preventScroll: true }); };
  const delMarker = () => { onMarkers && onMarkers(markers.filter((_, j) => j !== mSel)); setMSel(null); };
  const nextKey = () => { const t = allTimes.find(t => t > frame); setFrame(t ?? hi); };
  const onKey = e => {
    const k = e.key, step = e.shiftKey ? 10 : 1;
    if (k === "ArrowLeft") setFrame(frame - step);
    else if (k === "ArrowRight") setFrame(frame + step);
    else if (k === "Home") setFrame(lo);
    else if (k === "End") setFrame(hi);
    else if (k === ",") prevKey();
    else if (k === ".") nextKey();
    else if (k === " ") setPlaying(!playing);
    else if (k === "Delete" || k === "Backspace") { if (selCount) del(); else if (mSel != null) delMarker(); }
    else if (k === "Escape" && (selCount || mSel != null)) { setSel(new Set()); setMSel(null); }
    else if ((k === "m" || k === "M") && !e.ctrlKey && !e.metaKey && !e.altKey) addMarker();
    else if ((k === "a" || k === "A") && (e.ctrlKey || e.metaKey)) setSel(new Set(tracks.filter(t => !t.group || t.keys).flatMap(t => (t.keys || []).map(x => kid(t.id, x.t)))));
    else if (k === "=" || k === "+") zoomTo(ppf * 1.25);
    else if (k === "-") zoomTo(ppf / 1.25);
    else return;
    e.preventDefault();
  };

  // ruler ticks for the visible window only
  const major = STEPS.find(s => s * ppf >= 56) || STEPS[STEPS.length - 1];
  const minor = STEPS.find(s => major % s === 0 && s * ppf >= 7) || major;
  const fine = ppf >= 3 ? 1 : minor;
  const f0 = Math.max(0, Math.floor((view.sl - LPAD) / ppf / fine) * fine - major), f1 = Math.min(length, Math.ceil((view.sl + view.vw) / ppf) + major);
  const ticks = []; for (let f = f0; f <= f1; f += fine) ticks.push(f);
  const gridLayer = (step, a) => ({ img: "linear-gradient(90deg, rgba(255,255,255," + a + ") 1px, transparent 1px)", size: step * ppf + "px 100%" });
  const grid = [gridLayer(major, 0.085), gridLayer(fine, 0.035)].filter((g, i) => i === 0 || fine !== major);
  const isSel = (row, t) => row.summary ? row.kids.some(c => sel.has(kid(c.id, t))) : sel.has(kid(row.id, t));
  const shown = (row, t) => (df && !row.summary && !locked.has(row.id) && sel.has(kid(row.id, t))) ? t + df : t;
  const mono = { fontFamily: "var(--font-mono)" };
  // Current-frame column: a lit cell between its two edges; a solid line when cells are too thin to read as a column.
  const col = ppf >= 4 ? { width: ppf + 1 + "px", boxSizing: "border-box", background: "var(--accent-ring)", borderLeft: "1px solid var(--accent-glow)", borderRight: "1px solid var(--accent-glow)" }
    : { width: Math.max(1, ppf) + "px", background: "var(--accent)", opacity: 0.8 };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: height ? height + "px" : "100%", minHeight: 0, fontFamily: "var(--font-sans)" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "3px", padding: "4px 6px 4px 8px", flexShrink: 0, borderBottom: "1px solid rgba(0,0,0,0.5)", boxShadow: "var(--rule-hi)" }}>
        <Key tone="ghost" size={19} pad="0" title="First frame · Home" onClick={() => setFrame(lo)}>⇤</Key>
        <Key tone="ghost" size={19} pad="0" title="Previous key · ," onClick={prevKey}>◂</Key>
        <Key tone={playing ? "latch" : "ghost"} size={19} pad="0" width="26px" title={playing ? "Pause · Space" : "Play · Space"} onClick={() => setPlaying(!playing)}>{playing ? "❚❚" : "▶"}</Key>
        <Key tone="ghost" size={19} pad="0" title="Next key · ." onClick={nextKey}>▸</Key>
        <Key tone="ghost" size={19} pad="0" title="Last frame · End" onClick={() => setFrame(hi)}>⇥</Key>
        <span style={{ display: "flex", alignItems: "center", gap: "7px", marginLeft: "8px" }}>
          <span style={{ width: "60px" }}><NumberField value={frame} min={0} max={length} step={1} precision={0} onChange={setFrame} /></span>
          <span style={{ ...mono, fontSize: "10px", color: "var(--ink-dim)" }}>/ {length}</span>
          <span style={{ ...mono, fontSize: "10px", color: "var(--ink-value)", marginLeft: "4px" }}>{timecode(frame, fps)}</span>
          <span style={{ ...mono, fontSize: "9px", letterSpacing: "0.08em", color: "var(--ink-caption)" }}>{fps} FPS</span>
        </span>
        <span style={{ flex: 1 }}></span>
        {selCount ? <span style={{ ...mono, fontSize: "9.5px", color: "var(--ink-muted)", marginRight: "6px" }}>{selCount} {selCount === 1 ? "key" : "keys"}</span> : null}
        {onMarkers ? <Key tone="ghost" pad="0 7px" fontSize={10.5} title="Add marker at playhead · M" onClick={addMarker}>+ Marker</Key> : null}
        <Key tone={loop ? "latch" : "ghost"} size={19} pad="0" title={loop ? "Looping" + (range ? " in range" : "") : "Play once"} onClick={() => setLoop(!loop)}>⟲</Key>
        <span style={{ width: "6px" }}></span>
        <Key tone="ghost" size={19} pad="0" title="Zoom out · −" onClick={() => zoomTo(ppf / 1.25)}>−</Key>
        <Key tone="ghost" size={19} pad="0" title="Zoom in · =" onClick={() => zoomTo(ppf * 1.25)}>+</Key>
        <Key tone="ghost" pad="0 7px" fontSize={10.5} title={range ? "Fit range" : "Fit all"} onClick={fit}>Fit</Key>
      </div>
      <div ref={box} tabIndex={0} role="application" aria-label="Timeline" {...fp} onKeyDown={onKey} onScroll={measure}
        style={{ position: "relative", flex: 1, minHeight: 0, overflow: "auto", scrollbarWidth: "thin", ...ringStyle(ring, "inset") }}>
        <div ref={content} style={{ position: "relative", width: headerWidth + W + "px", minHeight: "100%" }}>
          <div style={{ position: "sticky", top: 0, zIndex: 3, display: "flex", height: RULER + "px", background: "var(--surface-dock-header-opaque)", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.6)" }}>
            <div style={{ position: "sticky", left: 0, zIndex: 4, flex: "none", width: headerWidth + "px", display: "flex", alignItems: "center", padding: "0 9px", boxSizing: "border-box",
              background: "var(--surface-dock-header-opaque)", borderRight: "1px solid rgba(0,0,0,0.6)", ...mono, fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>
              Tracks<span style={{ marginLeft: "6px", color: "var(--ink-caption)" }}>{tracks.filter(t => !t.group).length}</span>
            </div>
            <div ref={lane0} onMouseDown={rulerDown} style={{ position: "relative", flex: "none", width: W + "px", cursor: scrubbing ? "ew-resize" : "pointer", userSelect: "none" }}>
              {ticks.map(f => {
                const M = f % major === 0;
                return (
                  <span key={f} style={{ position: "absolute", left: X(f) + "px", bottom: 0, width: "1px", height: M ? "9px" : "4px", background: M ? "rgba(255,255,255,0.24)" : "rgba(255,255,255,0.11)" }}>
                    {M ? <span style={{ position: "absolute", left: "4px", bottom: "8px", ...mono, fontSize: "9px", color: f >= lo && f <= hi ? "var(--ink-muted)" : "var(--ink-disabled)" }}>{f}</span> : null}
                  </span>
                );
              })}
              {markers.map((m, i) => {
                const t = mDrag && mDrag.i === i ? mDrag.t : m.t, on = mSel === i, editing = mEdit && mEdit.i === i;
                return (
                  <span key={i} onMouseDown={e => editing ? e.stopPropagation() : markerDown(e, i)} onDoubleClick={e => { e.stopPropagation(); onMarkers && setMEdit({ i, text: m.label }); }}
                    title={m.label + " · " + m.t + (onMarkers ? " — drag to move, double-click to rename" : "")}
                    style={{ position: "absolute", left: Xc(t) + "px", top: "1px", zIndex: on ? 3 : 2, display: "flex", alignItems: "center", gap: "3px", marginLeft: "-4px", cursor: onMarkers ? (mDrag ? "grabbing" : "grab") : "pointer" }}>
                    <span style={{ flex: "none", width: 0, height: 0, borderLeft: "4px solid transparent", borderRight: "4px solid transparent", borderTop: "6px solid " + (on ? "var(--warn-rule)" : "var(--warn-meta)"), filter: on ? "drop-shadow(0 0 3px var(--warn-soft))" : "none" }}></span>
                    {editing ? (
                      <input autoFocus value={mEdit.text} spellCheck={false} onFocus={e => e.target.select()} onChange={e => setMEdit({ ...mEdit, text: e.target.value })} onBlur={commitName}
                        onKeyDown={e => { e.stopPropagation(); if (e.key === "Enter") commitName(); if (e.key === "Escape") { setMEdit(null); box.current.focus({ preventScroll: true }); } }}
                        style={{ width: Math.max(6, mEdit.text.length + 1) + "ch", height: "13px", padding: "0 3px", border: "1px solid var(--warn-rule)", borderRadius: "2px", outline: "none", background: "var(--well)", color: "var(--warn-banner-ink)", ...mono, fontSize: "8.5px" }} />
                    ) : (
                      <span style={{ ...mono, fontSize: "8.5px", lineHeight: "12px", whiteSpace: "nowrap", padding: "0 3px", borderRadius: "2px", color: on ? "var(--warn-banner-ink)" : "var(--warn-meta)",
                        background: on ? "var(--warn-soft)" : "var(--surface-dock-header-opaque)", userSelect: "none" }}>{m.label}</span>
                    )}
                  </span>
                );
              })}
              {range ? <>
                <span style={{ position: "absolute", left: X(lo) + "px", width: (hi - lo + 1) * ppf + "px", bottom: 0, height: "2px", background: "var(--accent)", opacity: 0.75 }}></span>
                {[0, 1].map(i => {
                  // Bracket at the exact cut: a 2px post on the frame edge with a lip pointing into the range.
                  const x = X(i ? hi + 1 : lo);
                  return (
                    <span key={i} title={(i ? "Range out · " + hi : "Range in · " + lo) + (onRange ? " — drag to move" : "")} onMouseDown={onRange ? e => rangeDown(e, i) : undefined}
                      style={{ position: "absolute", left: x - 5 + "px", bottom: 0, width: "10px", height: "14px", cursor: onRange ? "ew-resize" : "default", zIndex: 1 }}>
                      <span style={{ position: "absolute", left: "4px", bottom: 0, width: "2px", height: "14px", background: "var(--accent)", boxShadow: "0 0 3px var(--accent-glow)" }}></span>
                      <span style={{ position: "absolute", bottom: 0, left: i ? "0px" : "4px", width: "6px", height: "4px", background: "var(--accent)", borderRadius: i ? "2px 0 0 0" : "0 2px 0 0" }}></span>
                    </span>
                  );
                })}
              </> : null}
              <span style={{ position: "absolute", top: 0, bottom: 0, left: X(frame) + "px", ...col, pointerEvents: "none" }}></span>
              <span style={{ position: "absolute", left: Xc(frame) + "px", top: "3px", transform: "translateX(-50%)", zIndex: 1, padding: "1px 4px", borderRadius: "2px", background: "var(--accent)", color: "var(--surface-app)",
                ...mono, fontSize: "9px", fontWeight: 600, lineHeight: "11px", boxShadow: "0 1px 3px rgba(0,0,0,0.6)", pointerEvents: "none" }}>{frame}</span>
            </div>
          </div>
          <div style={{ position: "absolute", top: RULER + "px", bottom: 0, left: headerWidth + "px", width: W + "px", pointerEvents: "none",
            backgroundImage: grid.map(g => g.img).join(", "), backgroundSize: grid.map(g => g.size).join(", "), backgroundPosition: grid.map(() => LPAD + "px 0").join(", "), backgroundRepeat: "repeat-x" }}></div>
          {rows.map((row, i) => {
            const h = hov === row.id, dim = row.muted, keys = row.keys;
            return (
              <div key={row.id} onMouseEnter={() => setHov(row.id)} onMouseLeave={() => setHov(null)} style={{ display: "flex", height: ROW + "px", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.32)" }}>
                <div style={{ position: "sticky", left: 0, zIndex: 2, flex: "none", width: headerWidth + "px", display: "flex", alignItems: "center", gap: "5px", padding: "0 4px 0 " + (6 + row.d * 12) + "px", boxSizing: "border-box",
                  background: (h ? "linear-gradient(var(--row-hover), var(--row-hover)), " : "") + (row.group ? LABEL_BG_GROUP : LABEL_BG), borderRight: "1px solid rgba(0,0,0,0.6)" }}>
                  {row.group ? <span onClick={() => setCollapsed({ ...collapsed, [row.id]: !collapsed[row.id] })} style={{ width: "9px", flex: "none", fontSize: "7px", color: "var(--ink-body-2)", cursor: "pointer", display: "inline-block", transform: collapsed[row.id] ? "rotate(-90deg)" : "none" }}>▾</span>
                    : <span style={{ width: "9px", flex: "none" }}></span>}
                  {row.color ? <span style={{ flex: "none", width: "3px", height: "11px", borderRadius: "1px", background: row.color }}></span> : null}
                  <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontSize: "11px", fontWeight: row.group ? 600 : 400,
                    color: dim ? "var(--ink-disabled)" : row.group ? "var(--ink-title)" : "var(--ink-row)", textShadow: "var(--carve)" }}>{row.label}</span>
                  {[["muted", "M", "Mute track"], ["locked", "L", "Lock track"]].map(([p, g, tip]) => (h || row[p]) && onChange ? (
                    <Key key={p} tone={row[p] ? "latch" : "ghost"} size={15} pad="0" width="15px" fontSize={8.5} mono travel={1} title={row[p] ? (p === "muted" ? "Unmute track" : "Unlock track") : tip} onClick={() => setTrack(row.id, { [p]: !row[p] })}>{g}</Key>
                  ) : <span key={p} style={{ width: "15px", flex: "none" }}></span>)}
                </div>
                <div onMouseDown={laneDown} onDoubleClick={e => laneDbl(e, row)} style={{ position: "relative", flex: "none", width: W + "px",
                  background: row.group ? "rgba(255,255,255,0.025)" : i % 2 ? "var(--row-zebra)" : "transparent" }}>
                  {keys.length > 1 ? <span style={{ position: "absolute", top: "50%", left: Xc(shown(row, keys[0].t)) + "px", width: (shown(row, keys[keys.length - 1].t) - shown(row, keys[0].t)) * ppf + "px", height: "1px", marginTop: "-0.5px", background: dim || row.locked ? "rgba(255,255,255,0.08)" : row.summary ? "rgba(255,255,255,0.16)" : "rgba(255,255,255,0.28)" }}></span> : null}
                  {keys.map((k, j) => k.interp === "hold" && keys[j + 1] ? <span key={"h" + k.t} style={{ position: "absolute", top: "50%", marginTop: "-1.5px", height: "3px", left: Xc(shown(row, k.t)) + "px", width: Math.max(0, (shown(row, keys[j + 1].t) - shown(row, k.t)) * ppf) + "px", background: dim || row.locked ? "rgba(255,255,255,0.12)" : "rgba(255,255,255,0.36)", borderRadius: "1px" }}></span> : null)}
                  {keys.map(k => {
                    const s = isSel(row, k.t);
                    return (
                      <span key={k.t} onMouseDown={e => keyDown(e, row, k.t)} title={row.label + " · " + k.t + (k.interp ? " · " + k.interp : "")}
                        style={{ position: "absolute", top: 0, left: Xc(shown(row, k.t)) - 6 + "px", width: "12px", height: ROW + "px", display: "flex", alignItems: "center", justifyContent: "center", cursor: row.locked ? "default" : "ew-resize", opacity: dim ? 0.45 : 1, zIndex: s ? 1 : 0 }}>
                        {row.summary ? <span style={{ width: "5px", height: "5px", transform: "rotate(45deg)", background: s ? "var(--accent-tick)" : "var(--ink-caption)", border: "1px solid rgba(0,0,0,0.75)" }}></span>
                          : <KeyShape interp={k.interp} sel={s} dim={row.locked} />}
                      </span>
                    );
                  })}
                </div>
              </div>
            );
          })}
          <div style={{ position: "absolute", top: RULER + "px", bottom: 0, left: headerWidth + "px", width: W + "px", pointerEvents: "none" }}>
            {range ? <>
              <span style={{ position: "absolute", top: 0, bottom: 0, left: 0, width: X(lo) + "px", background: "rgba(0,0,0,0.32)" }}></span>
              <span style={{ position: "absolute", top: 0, bottom: 0, left: X(hi + 1) + "px", right: 0, background: "rgba(0,0,0,0.32)" }}></span>
              {[lo, hi + 1].map((f, i) => <span key={"cut" + i} style={{ position: "absolute", top: 0, bottom: 0, left: X(f) - (i ? 0 : 1) + "px", width: "1px", background: "var(--accent-glow)", opacity: 0.55 }}></span>)}
            </> : null}
            {markers.map((m, i) => <span key={i} style={{ position: "absolute", top: 0, bottom: 0, left: Xc(mDrag && mDrag.i === i ? mDrag.t : m.t) + "px", borderLeft: "1px dashed " + (mSel === i ? "var(--warn-rule)" : "var(--warn-soft)") }}></span>)}
            <span style={{ position: "absolute", top: 0, bottom: 0, left: X(frame) + "px", ...col }}></span>
          </div>
          {rows.length === 0 ? (
            <div style={{ position: "sticky", left: 0, width: "100%", maxWidth: view.vw + headerWidth + "px", height: "80px", display: "flex", alignItems: "center", justifyContent: "center", color: "var(--ink-dim)", fontSize: "11px" }}>No tracks · select an object to see its keys</div>
          ) : null}
          {marq ? <span style={{ position: "absolute", zIndex: 2, left: Math.min(marq.x0, marq.x1) + "px", top: Math.min(marq.y0, marq.y1) + "px", width: Math.abs(marq.x1 - marq.x0) + "px", height: Math.abs(marq.y1 - marq.y0) + "px",
            border: "1px solid var(--accent)", background: "var(--accent-ring)", pointerEvents: "none" }}></span> : null}
        </div>
      </div>
    </div>
  );
}
