import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

// 26px band, mono 10px. Left: dock toggles (latch to accent), then zones hairline-divided.
// zones = [node | { id, content, detail, title }, …] left-to-right; right = same, pushed to the end.
// A zone with `detail` becomes a button that opens a drop-up sheet anchored to it (left zones align
// left, right zones align right). One open at a time; closes on Escape, outside click, or re-click.
function Toggle({ glyph, on, onClick }) {
  const [h, setH] = React.useState(false);
  return (
    <span onClick={onClick} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
      style={{ display: "flex", alignItems: "center", justifyContent: "center", width: "var(--key-status)", height: "var(--key-status)", borderRadius: "var(--radius)", cursor: "pointer", fontSize: "11px",
        background: on ? "linear-gradient(180deg, var(--accent-toggle-top), var(--accent-toggle-bottom))" : h ? "#2f3338" : "transparent",
        border: "1px solid " + (on ? "rgba(0,0,0,0.55)" : "transparent"), boxShadow: on ? "var(--key-inset-latched)" : "none",
        color: on ? "var(--ink-on-latch)" : h ? "var(--ink-value)" : "var(--ink-muted)", boxSizing: "border-box" }}>{renderGlyph(glyph)}</span>
  );
}
const Div = () => <span style={{ width: "1px", height: "12px", flexShrink: 0, background: "var(--rule)", boxShadow: "var(--rule-hi-v)" }} />;
const isSpec = z => z && typeof z === "object" && !React.isValidElement(z) && "content" in z;

function Zone({ z, k, align, pad, open, setOpen }) {
  const [h, setH] = React.useState(false);
  if (!isSpec(z) || !z.detail) return <span style={{ display: "flex", alignItems: "center", gap: "6px", padding: "0 " + pad + "px" }}>{isSpec(z) ? z.content : z}</span>;
  const on = open === k;
  return (
    <span style={{ position: "relative", display: "flex", alignItems: "center", padding: "0 " + (pad - 5) + "px" }}>
      <span role="button" aria-haspopup="dialog" aria-expanded={on} title={z.title}
        onMouseDown={e => e.stopPropagation()} onClick={() => setOpen(on ? null : k)} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
        style={{ display: "flex", alignItems: "center", gap: "6px", height: "var(--key-status)", padding: "0 5px", borderRadius: "var(--radius)", cursor: "pointer", boxSizing: "border-box",
          border: "1px solid " + (on ? "rgba(0,0,0,0.6)" : "transparent"),
          background: on ? "rgba(0,0,0,0.38)" : h ? "#2f3338" : "transparent", boxShadow: on ? "inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)" : "none",
          color: on || h ? "var(--ink-value)" : "inherit" }}>
        {z.content}
        <span style={{ fontSize: "7px", marginLeft: "-1px", color: on ? "var(--accent)" : "var(--ink-dim)" }}>▴</span>
      </span>
      {on ? <div role="dialog" onMouseDown={e => e.stopPropagation()} style={{ position: "absolute", bottom: "calc(100% + 5px)", [align]: (pad - 5) + "px", zIndex: "var(--z-sheet)",
        minWidth: "200px", borderRadius: "var(--radius)", background: "var(--surface-sheet)", backdropFilter: "var(--blur-sheet)", WebkitBackdropFilter: "var(--blur-sheet)",
        border: "1px solid #030405", boxShadow: "var(--shadow-sheet)", boxSizing: "border-box", whiteSpace: "normal", color: "var(--ink-row)", cursor: "default" }}>{z.detail}</div> : null}
    </span>
  );
}

export function StatusBar({ toggles = [], onToggle, zones = [], right = [] }) {
  const [open, setOpen] = React.useState(null);
  React.useEffect(() => {
    if (open == null) return;
    const k = e => e.key === "Escape" && setOpen(null);
    const d = () => setOpen(null);
    window.addEventListener("keydown", k); window.addEventListener("mousedown", d);
    return () => { window.removeEventListener("keydown", k); window.removeEventListener("mousedown", d); };
  }, [open]);
  const key = (side, z, i) => side + ":" + (isSpec(z) && z.id ? z.id : i);
  return (
    <div style={{ position: "relative", display: "flex", alignItems: "center", height: "var(--h-statusbar)", padding: "0 6px", boxSizing: "border-box", background: "var(--surface-status)", borderTop: "1px solid #040506",
      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09)", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-muted)", whiteSpace: "nowrap" }}>
      {toggles.length ? <span style={{ display: "flex", gap: "2px", paddingRight: "9px" }}>{toggles.map(t => <Toggle key={t.id} glyph={t.glyph} on={t.on} onClick={() => onToggle && onToggle(t.id)} />)}</span> : null}
      {zones.map((z, i) => <React.Fragment key={i}>{i || toggles.length ? <Div /> : null}<Zone z={z} k={key("l", z, i)} align="left" pad={11} open={open} setOpen={setOpen} /></React.Fragment>)}
      <span style={{ marginLeft: "auto", display: "flex", alignItems: "center" }}>
        {right.map((z, i) => <React.Fragment key={i}>{i ? <Div /> : null}<Zone z={z} k={key("r", z, i)} align="right" pad={9} open={open} setOpen={setOpen} /></React.Fragment>)}
      </span>
    </div>
  );
}
