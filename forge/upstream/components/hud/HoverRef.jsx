import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { StatBar } from "./StatBar.jsx";

// Highlighted inline term that opens a stat card on hover (game log / codex / tooltip text).
// Opens after `delay` ms, has a 120ms grace so the pointer can travel into the card, and stays open while the card is hovered.
// Refs inside a card open child cards and keep every ancestor open (CK3-style nesting). Click pins a card; Esc closes pins.
// Keyboard: Tab focuses the term and opens it; Enter pins.
const PopCtx = React.createContext(null);
const caps = { fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase" };
const TONE = { good: "var(--ok)", bad: "var(--danger-text)", warn: "var(--warn-meta)", accent: "var(--accent)" };

function Card({ card }) {
  const c = card;
  return <>
    <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
      {c.icon ? <span style={{ width: "26px", height: "26px", flexShrink: 0, display: "flex", alignItems: "center", justifyContent: "center", borderRadius: "var(--radius)", background: "var(--well)", boxShadow: "var(--well-inset-row)", color: c.colour || "var(--ink-icon)" }}>
        <Icon name={c.icon} weight="fill" size={15} /></span> : null}
      <div style={{ display: "flex", flexDirection: "column", gap: "1px", minWidth: 0 }}>
        <span style={{ fontSize: "var(--text-body)", fontWeight: 500, color: c.colour || "var(--ink-max)" }}>{c.title}</span>
        {c.subtitle ? <span style={{ ...caps, color: "var(--ink-caption)" }}>{c.subtitle}</span> : null}
      </div>
    </div>
    {c.stats && c.stats.length ? <div style={{ display: "flex", flexDirection: "column", gap: "1px" }}>
      {c.stats.map(([k, v, tone], i) => <div key={i} style={{ display: "flex", gap: "14px", fontSize: "var(--text-row)", minHeight: "16px", alignItems: "center" }}>
        <span style={{ color: "var(--ink-2)" }}>{k}</span>
        <span style={{ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", fontVariantNumeric: "tabular-nums", color: TONE[tone] || "var(--ink-value)" }}>{v}</span></div>)}
    </div> : null}
    {c.meters && c.meters.length ? <div style={{ display: "flex", flexDirection: "column", gap: "2px" }}>{c.meters.map((m, i) => <StatBar key={i} labelWidth={64} {...m} />)}</div> : null}
    {c.body ? <div style={{ fontSize: "var(--text-row)", lineHeight: "16px", color: "var(--ink-row)", textWrap: "pretty" }}>{c.body}</div> : null}
    {c.footer ? <div style={{ fontSize: "var(--text-row)", color: "var(--ink-dim)", fontStyle: "italic", textWrap: "pretty" }}>{c.footer}</div> : null}
  </>;
}

export function HoverRef({ children, card, content, colour, delay = 220, width = 240, side = "bottom", underline = "dotted", onClick }) {
  const parent = React.useContext(PopCtx);
  const ref = React.useRef(null), pop = React.useRef(null);
  const [open, setOpen] = React.useState(false);
  const [pinned, setPinned] = React.useState(false);
  const [pos, setPos] = React.useState(null);
  const [hold, setHold] = React.useState(0);
  const over = React.useRef({ term: false, pop: false }), timer = React.useRef(null);
  const ctx = React.useMemo(() => ({ hold: on => setHold(n => Math.max(0, n + (on ? 1 : -1))) }), []);
  const evaluate = () => { clearTimeout(timer.current);
    if (over.current.term || over.current.pop) { if (!open) timer.current = setTimeout(() => setOpen(true), over.current.pop ? 0 : delay); }
    else timer.current = setTimeout(() => setOpen(false), 120); };
  React.useEffect(() => () => clearTimeout(timer.current), []);
  const visible = open || pinned || hold > 0;
  React.useEffect(() => { if (!parent || !visible) return; parent.hold(true); return () => parent.hold(false); }, [visible]);
  React.useLayoutEffect(() => {
    if (!visible || !ref.current) return;
    const place = () => {
      const r = ref.current.getClientRects()[0] || ref.current.getBoundingClientRect(), vw = window.innerWidth, vh = window.innerHeight, ph = pop.current ? pop.current.offsetHeight : 140;
      const below = side === "bottom" ? r.bottom + ph + 8 < vh || r.top - ph - 8 < 0 : r.top - ph - 8 < 0;
      setPos({ left: Math.max(6, Math.min(vw - width - 6, r.left - 10)), top: below ? r.bottom + 6 : r.top - ph - 6 });
    };
    place(); const id = requestAnimationFrame(place);
    window.addEventListener("scroll", place, true); window.addEventListener("resize", place);
    return () => { cancelAnimationFrame(id); window.removeEventListener("scroll", place, true); window.removeEventListener("resize", place); };
  }, [visible, width, side]);
  React.useEffect(() => { if (!pinned) return; const k = e => { if (e.key === "Escape") { setPinned(false); setOpen(false); } }; window.addEventListener("keydown", k); return () => window.removeEventListener("keydown", k); }, [pinned]);
  const ink = colour || "var(--accent-match)";
  const body = typeof content === "function" ? content() : content || (card ? <Card card={card} /> : null);
  return <>
    <span ref={ref} tabIndex={0} role="button" aria-expanded={visible}
      onMouseEnter={() => { over.current.term = true; evaluate(); }} onMouseLeave={() => { over.current.term = false; evaluate(); }}
      onFocus={() => { over.current.term = true; clearTimeout(timer.current); setOpen(true); }} onBlur={() => { over.current.term = false; evaluate(); }}
      onClick={e => { e.stopPropagation(); setPinned(p => !p); setOpen(true); onClick && onClick(e); }}
      onKeyDown={e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); setPinned(p => !p); } if (e.key === "Escape") { setPinned(false); setOpen(false); } }}
      style={{ color: ink, cursor: "help", outline: "none", borderRadius: "var(--radius)", fontWeight: 500,
        textDecorationLine: underline === "none" ? "none" : "underline", textDecorationStyle: underline, textDecorationColor: "color-mix(in oklch, " + ink + " 55%, transparent)", textUnderlineOffset: "3px", textDecorationThickness: "1px",
        background: visible ? "color-mix(in oklch, " + ink + " 16%, transparent)" : "transparent", boxShadow: visible ? "0 0 0 2px color-mix(in oklch, " + ink + " 16%, transparent)" : "none" }}>{children}</span>
    {visible && body ? window.ReactDOM.createPortal(<PopCtx.Provider value={ctx}>
      <div ref={pop} role="tooltip" onMouseEnter={() => { over.current.pop = true; evaluate(); }} onMouseLeave={() => { over.current.pop = false; evaluate(); }}
        style={{ position: "fixed", left: (pos ? pos.left : -9999) + "px", top: (pos ? pos.top : -9999) + "px", width: width + "px", boxSizing: "border-box", zIndex: "var(--z-tooltip)",
          padding: "9px 10px", display: "flex", flexDirection: "column", gap: "8px", borderRadius: "var(--radius-panel)", fontFamily: "var(--font-sans)",
          background: "var(--surface-tooltip)", backdropFilter: "var(--blur-tooltip)", border: "1px solid " + (pinned ? "var(--accent)" : "rgba(0,0,0,0.7)"),
          boxShadow: (pinned ? "0 0 0 1px var(--accent-ring), " : "") + "var(--shadow-tooltip)", borderTop: "2px solid " + (colour || "rgba(255,255,255,0.12)") }}>
        {pinned ? <button type="button" onClick={() => { setPinned(false); setOpen(false); }} title="Unpin (Esc)" style={{ position: "absolute", right: "4px", top: "4px", width: "18px", height: "18px", padding: 0, border: 0, background: "none", cursor: "pointer", color: "var(--ink-dim)", display: "flex", alignItems: "center", justifyContent: "center" }}>
          <Icon name="push-pin" weight="fill" size={11} /></button> : null}
        {body}
      </div></PopCtx.Provider>, document.body) : null}
  </>;
}
