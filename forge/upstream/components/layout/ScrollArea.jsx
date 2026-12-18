import React from "react";
import { Key } from "../keys/Key.jsx";

// Native bars hidden; the bar is drawn as the renderer must draw it: a sunken 13px gutter,
// hollow step keys at each end, a raised thumb (min 22px). Overlay mode: 9px, no steps.
// Scrolling is the one animated thing in Forge: wheel, thumb drag and step keys settle to their
// target over --scroll-settle (220ms) ease-out; new input retargets. Reduced motion: instant.
// Overlay bars float over content. The content owns clearance: ScrollArea publishes --scroll-gutter
// (13px for a persistent overlay bar, 0 for a gutter bar or a fading one) and rows pad their
// right edge by it so right-aligned text never sits under the thumb. Backgrounds stay full-bleed.
export function ScrollArea({ height = 176, children, overlay = false, fade = false, style }) {
  const fading = overlay && fade;
  const [awake, setAwake] = React.useState(false);
  const nap = React.useRef(null);
  const wake = () => { if (!fading) return; setAwake(true); clearTimeout(nap.current); nap.current = setTimeout(() => setAwake(false), 800); };
  React.useEffect(() => () => clearTimeout(nap.current), []);
  const el = React.useRef(null);
  const [m, setM] = React.useState({ top: 0, ch: 1, sh: 1 });
  const [hover, setHover] = React.useState(false);
  const [drag, setDrag] = React.useState(null);
  const tgt = React.useRef(null), anim = React.useRef(null);
  const measure = () => { wake(); const e = el.current; if (e) setM({ top: e.scrollTop, ch: e.clientHeight, sh: e.scrollHeight }); };
  React.useEffect(() => { const e = el.current; if (e) setM({ top: e.scrollTop, ch: e.clientHeight, sh: e.scrollHeight }); const id = setTimeout(measure, 60); return () => clearTimeout(id); }, [children]);
  const scrollTo = to => {
    const e = el.current; if (!e) return false;
    const from = e.scrollTop;
    to = Math.max(0, Math.min(e.scrollHeight - e.clientHeight, to));
    if (Math.abs(to - (tgt.current != null ? tgt.current : from)) < 0.5) return false;
    tgt.current = to;
    const dur = parseFloat(getComputedStyle(e).getPropertyValue("--scroll-settle")) || 220;
    if (window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches) { e.scrollTop = to; tgt.current = null; measure(); return true; }
    cancelAnimationFrame(anim.current);
    const t0 = performance.now();
    const tick = now => {
      const p = Math.min(1, (now - t0) / dur);
      e.scrollTop = from + (to - from) * (1 - Math.pow(1 - p, 3));
      measure();
      if (p < 1) anim.current = requestAnimationFrame(tick); else tgt.current = null;
    };
    anim.current = requestAnimationFrame(tick);
    return true;
  };
  React.useEffect(() => {
    const e = el.current; if (!e) return;
    const wheel = ev => {
      if (ev.ctrlKey) return;
      const d = ev.deltaY * (ev.deltaMode === 1 ? 16 : ev.deltaMode === 2 ? e.clientHeight : 1);
      if (scrollTo((tgt.current != null ? tgt.current : e.scrollTop) + d)) ev.preventDefault();
    };
    e.addEventListener("wheel", wheel, { passive: false });
    return () => { e.removeEventListener("wheel", wheel); cancelAnimationFrame(anim.current); };
  }, []);
  const th = overlay ? 9 : 13, step = overlay ? 0 : th;
  const track = Math.max(0, m.ch - step * 2);
  const can = m.sh - m.ch > 1;
  const thumb = Math.max(22, Math.round(track * Math.min(1, m.ch / m.sh)));
  const shownTop = drag && tgt.current != null ? tgt.current : m.top; // thumb tracks the pointer; content settles behind it
  const off = Math.round((track - thumb) * Math.min(1, shownTop / Math.max(1, m.sh - m.ch)));
  React.useEffect(() => {
    if (!drag) return;
    const mv = e => { const e2 = el.current; const f = Math.min(1, Math.max(0, (drag.t + e.clientY - drag.y) / Math.max(1, track - thumb))); scrollTo(f * (e2.scrollHeight - e2.clientHeight)); };
    const up = () => setDrag(null);
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
    return () => { window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up); };
  }, [drag]);
  const face = drag
    ? { background: "linear-gradient(180deg, rgba(255,255,255,0.1), rgba(255,255,255,0.04))", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07), inset 0 2px 4px rgba(0,0,0,0.45)" }
    : hover ? { background: "linear-gradient(180deg, rgba(255,255,255,0.25), rgba(255,255,255,0.11))", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), inset 0 -1px 0 rgba(0,0,0,0.3)" }
    : { background: "linear-gradient(180deg, rgba(255,255,255,0.19), rgba(255,255,255,0.07))", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.22), inset 0 -1px 0 rgba(0,0,0,0.3)" };
  const thumbEl = <span onMouseDown={e => { e.preventDefault(); e.stopPropagation(); setDrag({ y: e.clientY, t: off }); }} onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}
    style={{ position: "absolute", left: overlay ? 0 : "2px", right: overlay ? 0 : "2px", top: off + "px", height: thumb + "px", borderRadius: "var(--radius)", border: "1px solid rgba(0,0,0,0.55)", boxSizing: "border-box", display: can ? "block" : "none", ...face }} />;
  const stepBy = d => () => { const e = el.current; scrollTo((tgt.current != null ? tgt.current : e.scrollTop) + d * 34); };
  return (
    <div style={{ position: "relative", display: "grid", gridTemplateColumns: overlay ? "minmax(0, 1fr)" : "minmax(0, 1fr) 13px", height: height + "px", borderRadius: "var(--radius)",
      background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)", overflow: "hidden", ...style }}>
      <div ref={el} onScroll={measure} className="forge-noscrollbar" style={{ overflowY: "auto", scrollbarWidth: "none", "--scroll-gutter": overlay && !fade ? "13px" : "0px" }}>{children}</div>
      {overlay
        ? <span onMouseEnter={wake} onMouseMove={wake} style={{ position: "absolute", top: "2px", bottom: "2px", right: "2px", width: th + "px", display: can ? "block" : "none",
            opacity: !fading || awake || hover || drag ? 1 : 0, transition: "opacity 160ms ease-out" }}>{thumbEl}</span>
        : <div style={{ display: "flex", flexDirection: "column", background: "rgba(0,0,0,0.46)", boxShadow: "inset 1px 0 0 rgba(0,0,0,0.6), inset -1px 0 0 rgba(255,255,255,0.05)" }}>
            <Key hollow travel={1} size={13} pad="0" fontSize={6} color="var(--ink-chip)" onClick={stepBy(-1)}>▲</Key>
            <span style={{ position: "relative", flex: 1, boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)" }}>{thumbEl}</span>
            <Key hollow travel={1} size={13} pad="0" fontSize={6} color="var(--ink-chip)" onClick={stepBy(1)}>▼</Key>
          </div>}
    </div>
  );
}
