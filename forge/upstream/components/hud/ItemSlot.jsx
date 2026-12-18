import React from "react";
import { Icon } from "../keys/Icon.jsx";

// Inventory / equipment slot: a square sunken well. Empty shows the slot's name (or glyph) in disabled ink;
// filled lifts slightly and shows the item icon or a 4-letter abbreviation, count bottom-right. Selected = accent edge.
export function ItemSlot({ item, slot, slotIcon, size = 40, selected = false, disabled = false, onClick, title }) {
  const [hot, setHot] = React.useState(false);
  const filled = !!item;
  const ab = item ? (item.short || item.name.replace(/[^A-Za-z0-9]/g, "").slice(0, 4)).toUpperCase() : null;
  const edge = selected ? "var(--accent)" : hot && !disabled ? "rgba(255,255,255,0.22)" : "var(--well-border)";
  return (
    <button type="button" disabled={disabled} onClick={onClick} title={title || (item ? item.name : slot ? slot + ": empty" : "Empty")}
      onMouseEnter={() => setHot(true)} onMouseLeave={() => setHot(false)}
      style={{ position: "relative", width: size + "px", height: size + "px", flexShrink: 0, padding: 0, boxSizing: "border-box", cursor: disabled ? "default" : onClick ? "pointer" : "default",
        borderRadius: "var(--radius)", border: "1px solid " + edge, outline: "none", opacity: disabled ? 0.45 : 1,
        background: filled ? "linear-gradient(180deg, rgba(255,255,255,0.07), rgba(255,255,255,0.02)), var(--well)" : "var(--well)",
        boxShadow: selected ? "0 0 0 1px var(--accent-ring), 0 0 8px var(--accent-glow), var(--well-inset-row)" : filled ? "inset 0 1px 0 rgba(255,255,255,0.08), 0 1px 0 rgba(255,255,255,0.05)" : "var(--well-inset)",
        display: "flex", alignItems: "center", justifyContent: "center", color: filled ? "var(--ink-max)" : "var(--ink-disabled)" }}>
      {filled ? (item.icon ? <Icon name={item.icon} weight={selected ? "fill" : "regular"} size={Math.round(size * 0.5)} />
        : <span style={{ fontFamily: "var(--font-mono)", fontSize: Math.max(8, Math.round(size * 0.22)) + "px", letterSpacing: "0.04em", fontWeight: 500 }}>{ab}</span>)
        : slotIcon ? <Icon name={slotIcon} size={Math.round(size * 0.42)} style={{ opacity: 0.7 }} />
        : slot ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "8px", letterSpacing: "var(--track-caption)", textTransform: "uppercase" }}>{slot.slice(0, 4)}</span> : null}
      {item && item.count > 1 ? <span style={{ position: "absolute", right: "2px", bottom: "1px", fontFamily: "var(--font-mono)", fontSize: "9px", lineHeight: "10px", fontVariantNumeric: "tabular-nums",
        color: "var(--ink-value)", textShadow: "0 0 2px #000, 0 1px 1px #000" }}>{item.count > 999 ? Math.floor(item.count / 1000) + "k" : item.count}</span> : null}
    </button>
  );
}
