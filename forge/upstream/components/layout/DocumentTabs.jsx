import React from "react";
import { Key } from "../keys/Key.jsx";
import { useFocusRing, ringStyle, isActivate } from "./focus.js";

// Active tab is a face plate lifted flush with the content below; inactive tabs sit recessed.
// The dirty dot becomes the close key on hover.
export function DocumentTabs({ docs = [], value, onChange, onClose, children, gap, inset, tabPadding }) {
  const px = v => typeof v === "number" ? v + "px" : v;
  const [hov, setHov] = React.useState(null);
  const [ring, fp] = useFocusRing();
  const [fid, setFid] = React.useState(null);
  return (
    <div style={{ borderRadius: "var(--radius)", border: "1px solid var(--edge-hard)", overflow: "hidden", background: "rgba(0,0,0,0.3)" }}>
      <div style={{ display: "flex", alignItems: "stretch", height: "var(--h-doc-tab)", gap: gap != null ? px(gap) : "var(--tab-gap)", padding: "0 " + (inset != null ? px(inset) : "var(--tab-strip-pad)"), background: "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.012))", borderBottom: "1px solid var(--rule)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)" }}>
        {docs.map(d => {
          const a = value === d.id, h = hov === d.id;
          return (
            <span key={d.id} tabIndex={0} role="tab" aria-selected={a} onFocus={e => { fp.onFocus(e); setFid(d.id); }} onBlur={fp.onBlur}
              onKeyDown={e => { if (isActivate(e)) { e.preventDefault(); onChange && onChange(d.id); } }}
              onClick={() => onChange && onChange(d.id)} onMouseEnter={() => setHov(d.id)} onMouseLeave={() => setHov(null)}
              style={{ display: "flex", alignItems: "center", gap: "6px", padding: "0 " + (tabPadding != null ? px(tabPadding) : "var(--tab-pad-x)"), marginTop: a ? "2px" : 0, marginBottom: a ? 0 : "2px",
                borderTopLeftRadius: "var(--radius)", borderTopRightRadius: "var(--radius)", cursor: "pointer", userSelect: "none",
                background: a ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.045))" : h ? "rgba(255,255,255,0.07)" : "rgba(0,0,0,0.22)",
                border: "1px solid rgba(0,0,0," + (a ? 0.55 : 0.35) + ")", borderBottom: "none",
                boxShadow: a ? "inset 0 1px 0 rgba(255,255,255,0.24)" : "inset 0 2px 3px rgba(0,0,0,0.3)", ...ringStyle(ring && fid === d.id, "inset") }}>
              <span style={{ fontSize: "var(--text-menu)", whiteSpace: "nowrap", color: a ? "var(--ink-max)" : h ? "var(--ink-title)" : "var(--ink-tab)", textShadow: "var(--carve)" }}>{d.label}</span>
              {h || !d.dirty
                ? <span onClick={e => { e.stopPropagation(); onClose && onClose(d.id); }} style={{ width: "12px", textAlign: "center", fontSize: "11px", color: h ? "var(--ink-cell)" : "transparent" }}>×</span>
                : <span style={{ width: "5px", height: "5px", margin: "0 3.5px", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 5px oklch(0.74 0.11 var(--hue-accent) / 0.5)" }} />}
            </span>
          );
        })}
        <span style={{ marginLeft: "auto", display: "flex", alignItems: "center" }}><Key tone="ghost" size={17} pad="0">⋯</Key></span>
      </div>
      {children}
    </div>
  );
}
