import React from "react";
import { FilterChip } from "../keys/FilterChip.jsx";

// One scrolling row of FilterChips — replaces stacked/wrapping chip rows on touch. "All" (optional)
// is exclusive: picking it clears the rest, clearing the rest selects it. Edges fade where the rail
// scrolls on. Items carry an optional swatch and a mono figure (count, total).
export function ChipRail({ items = [], value, onChange, multi = true, all = "All", inset = 16 }) {
  const ref = React.useRef(null);
  const [edge, setEdge] = React.useState({ l: false, r: false });
  const sel = Array.isArray(value) ? value : value == null ? [] : [value];
  const upd = () => { const el = ref.current; if (!el) return; setEdge({ l: el.scrollLeft > 2, r: el.scrollLeft + el.clientWidth < el.scrollWidth - 2 }); };
  React.useLayoutEffect(() => { upd(); const el = ref.current; if (!el) return; const ro = new ResizeObserver(upd); ro.observe(el); return () => ro.disconnect(); }, [items.length]);
  const pick = (id, on) => {
    if (!onChange) return;
    if (!multi) return onChange(on ? id : (all ? null : id));
    if (id === null) return onChange([]);
    const next = on ? [...sel, id] : sel.filter(x => x !== id);
    onChange(next.length === items.length && all ? [] : next);
  };
  const fade = (edge.l ? "transparent 0, #000 28px" : "#000 0") + ", " + (edge.r ? "#000 calc(100% - 28px), transparent 100%" : "#000 100%");
  const chip = (id, label, swatch, figure, on) => (
    <FilterChip key={id ?? "__all"} on={on} onChange={v => pick(id, v)}>
      <span style={{ display: "inline-flex", alignItems: "center", gap: "6px", whiteSpace: "nowrap" }}>
        {swatch ? <span style={{ width: "8px", height: "8px", borderRadius: "2px", background: swatch, boxShadow: "0 0 0 1px rgba(0,0,0,0.6)", flex: "none" }} /> : null}
        <span>{label}</span>
        {figure != null ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "0.92em", opacity: 0.72 }}>{figure}</span> : null}
      </span>
    </FilterChip>
  );
  return (
    <div ref={ref} onScroll={upd} role="group" style={{ display: "flex", alignItems: "center", gap: "4px", overflowX: "auto", scrollbarWidth: "none", padding: "0 " + inset + "px", scrollPaddingInline: inset + "px",
      WebkitMaskImage: "linear-gradient(90deg, " + fade + ")", maskImage: "linear-gradient(90deg, " + fade + ")" }}>
      {all ? chip(null, all, null, null, sel.length === 0) : null}
      {items.map(it => chip(it.id, it.label, it.swatch, it.figure, sel.includes(it.id)))}
    </div>
  );
}
