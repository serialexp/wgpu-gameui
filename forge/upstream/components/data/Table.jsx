import React from "react";

// Dense sortable table. Zebra at 1.8% white; selection fills accent with dark ink.
// columns = [{ id, label, align?, width? }]; rows = [{ id, ...cells }]; render(col,row,sel) optional.
export function Table({ columns = [], rows = [], sort, onSort, selected, onSelect, render, hovered, onHover }) {
  const [own, setOwn] = React.useState(null);
  const hov = hovered !== undefined ? hovered : own;
  const setHov = id => { if (hovered === undefined) setOwn(id); if (onHover) onHover(id); };
  const tpl = columns.map((c, i) => c.width || (i === 0 ? "minmax(0, 1.6fr)" : "minmax(0, 1fr)")).join(" ");
  return (
    <div style={{ borderRadius: "var(--radius)", overflow: "hidden", border: "1px solid var(--edge-hard)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.06)", background: "rgba(0,0,0,0.3)" }}>
      <div style={{ display: "grid", gridTemplateColumns: tpl, background: "linear-gradient(180deg, rgba(255,255,255,0.09), rgba(255,255,255,0.025))", borderBottom: "1px solid var(--rule)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.14)" }}>
        {columns.map((c, i) => (
          <span key={c.id} onClick={() => onSort && onSort(c.id)} style={{ padding: "5px 9px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.12em", textTransform: "uppercase",
            color: sort === c.id ? "var(--ink-menu)" : "var(--ink-body-2)", cursor: onSort ? "pointer" : "default", textAlign: c.align || (i === 0 ? "left" : "right"), textShadow: "0 -1px 0 rgba(0,0,0,0.6)" }}>
            {c.label}{sort === c.id ? " ▾" : ""}
          </span>
        ))}
      </div>
      {rows.map((r, ri) => {
        const sel = selected === r.id, h = hov === r.id;
        return (
          <div key={r.id} onClick={() => onSelect && onSelect(r.id)} onMouseEnter={() => setHov(r.id)} onMouseLeave={() => setHov(null)}
            style={{ display: "grid", gridTemplateColumns: tpl, alignItems: "center", cursor: "pointer", userSelect: "none", borderTop: "1px solid rgba(0,0,0,0.35)",
              background: sel ? "var(--accent)" : h ? "rgba(255,255,255,0.05)" : ri % 2 ? "rgba(255,255,255,0.018)" : "transparent", boxShadow: sel ? "inset 0 1px 0 rgba(255,255,255,0.28)" : "none" }}>
            {columns.map((c, i) => (
              <span key={c.id} style={i === 0
                ? { padding: "5px 9px", fontSize: "var(--text-menu)", color: sel ? "var(--ink-on-accent)" : "var(--ink-title)", fontWeight: sel ? 500 : 400, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }
                : { padding: "5px 9px", fontFamily: "var(--font-mono)", fontSize: "var(--text-dense)", textAlign: c.align || "right", color: sel ? "var(--ink-on-accent)" : "var(--ink-chip)" }}>
                {render ? render(c, r, sel) : r[c.id]}
              </span>
            ))}
          </div>
        );
      })}
    </div>
  );
}
