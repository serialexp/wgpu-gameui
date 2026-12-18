import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { ringStyle, isActivate } from "./focus.js";

// Full-width tab strip: tabs share the bar equally (flex 1 1 0) and ellipsize. The active tab
// stands up out of the bar (raised, lit top edge, drops 2px to meet the content); the rest sit
// recessed. Roving tabindex: ←/→ move and select (skipping disabled), Home/End jump.
// tabs = [{ id, label, glyph?, thumb?, count?, dirty?, disabled?, reason? }]
export function SpanTabs({ tabs = [], value, onChange, height = 27, gap, inset, tabPadding, style }) {
  const px = v => typeof v === "number" ? v + "px" : v;
  const [local, setLocal] = React.useState(null);
  const [ring, setRing] = React.useState(null);
  const refs = React.useRef({});
  const cur = value != null ? value : local != null ? local : tabs[0] && tabs[0].id;
  const pick = id => { setLocal(id); onChange && onChange(id); };
  const key = (e, i) => {
    const on = tabs.map((t, j) => j).filter(j => !tabs[j].disabled);
    if (!on.length) return;
    let n = null;
    if (e.key === "ArrowRight") n = on.find(j => j > i) ?? on[0];
    if (e.key === "ArrowLeft") n = [...on].reverse().find(j => j < i) ?? on[on.length - 1];
    if (e.key === "Home") n = on[0];
    if (e.key === "End") n = on[on.length - 1];
    if (n != null) { e.preventDefault(); pick(tabs[n].id); refs.current[tabs[n].id] && refs.current[tabs[n].id].focus(); return; }
    if (isActivate(e) && !tabs[i].disabled) { e.preventDefault(); pick(tabs[i].id); }
  };
  return (
    <div role="tablist" style={{ display: "flex", alignItems: "stretch", gap: gap != null ? px(gap) : "var(--tab-gap)", height: height + "px", padding: "0 " + (inset != null ? px(inset) : "var(--tab-strip-pad)"), boxSizing: "border-box",
      background: "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.012))", borderBottom: "1px solid var(--rule)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)", fontFamily: "var(--font-sans)", ...style }}>
      {tabs.map((t, i) => {
        const a = t.id === cur, off = !!t.disabled;
        return (
          <SpanTab key={t.id} padX={tabPadding != null ? px(tabPadding) : "var(--tab-pad-x)"} t={t} a={a} off={off} ring={ring === t.id} refCb={el => { refs.current[t.id] = el; }}
            onClick={() => !off && pick(t.id)} onKeyDown={e => key(e, i)}
            onFocus={e => { let v = true; try { v = e.currentTarget.matches(":focus-visible"); } catch (_) {} setRing(v ? t.id : null); }} onBlur={() => setRing(null)} />
        );
      })}
    </div>
  );
}

function SpanTab({ padX, t, a, off, ring, refCb, onClick, onKeyDown, onFocus, onBlur }) {
  const [h, setH] = React.useState(false);
  return (
    <span ref={refCb} role="tab" aria-selected={a} aria-disabled={off || undefined} tabIndex={a ? 0 : -1} title={off && t.reason ? t.reason : undefined}
      onClick={onClick} onKeyDown={onKeyDown} onFocus={onFocus} onBlur={onBlur} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
      style={{ flex: "1 1 0", minWidth: 0, display: "flex", alignItems: "center", justifyContent: "center", gap: "6px", padding: "0 " + padX,
        marginTop: a ? "2px" : 0, marginBottom: a ? 0 : "2px", border: "1px solid " + (a ? "rgba(0,0,0,0.55)" : "rgba(0,0,0,0.35)"), borderBottom: "none",
        borderTopLeftRadius: "var(--radius)", borderTopRightRadius: "var(--radius)",
        background: a ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.045))" : h && !off ? "rgba(255,255,255,0.07)" : "rgba(0,0,0,0.22)",
        boxShadow: a ? "inset 0 1px 0 rgba(255,255,255,0.24)" : "inset 0 2px 3px rgba(0,0,0,0.3)",
        cursor: off ? "default" : "pointer", userSelect: "none", opacity: off ? 0.45 : 1, ...ringStyle(ring, "inset") }}>
      {t.glyph ? <span style={{ fontSize: "10px", color: off ? "var(--ink-disabled-glyph)" : a ? "var(--ink-icon)" : "var(--ink-caption)" }}>{renderGlyph(t.glyph)}</span> : null}
      <span style={{ fontSize: "var(--text-menu)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", color: off ? "var(--ink-disabled)" : a ? "var(--ink-max)" : "var(--ink-tab)", textShadow: "var(--carve)" }}>{t.label}</span>
      {t.count != null && t.count !== "" ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-caption)" }}>{t.count}</span> : null}
      {t.dirty && !a ? <span style={{ width: "5px", height: "5px", flex: "none", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 5px var(--accent-glow)" }}></span> : null}
    </span>
  );
}
