import React from "react";
import { Key } from "./Key.jsx";
import { MenuSheet } from "../chrome/MenuSheet.jsx";

// Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives
// (merge methods, export formats). Two keys of one tone a 1px seam apart, inner corners
// squared so they read as one control; the ▾ half stays held while its menu is open. Its glyph
// keeps the label's line height (11px × 1.2) so both halves are the same height.
// The menu closes on pick, outside press or Esc. The consumer owns what a pick does:
// switch the main half to it (a preference, like a merge method) or run it once.
const SPLIT_TONE = { primary: "accent", default: "default", danger: "danger" };

export function SplitButton({ variant = "default", children, onClick, items = [], onSelect, disabled = false, menuDisabled, menuTitle, menuMinWidth = 200, align = "end", title, style }) {
  const [open, setOpen] = React.useState(false);
  const root = React.useRef(null);
  React.useEffect(() => {
    if (!open) return;
    const down = e => { if (root.current && !root.current.contains(e.target)) setOpen(false); };
    const key = e => { if (e.key === "Escape") { e.stopPropagation(); setOpen(false); } };
    document.addEventListener("mousedown", down, true);
    window.addEventListener("keydown", key, true);
    return () => { document.removeEventListener("mousedown", down, true); window.removeEventListener("keydown", key, true); };
  }, [open]);
  const tone = SPLIT_TONE[variant] || "default";
  const offMenu = disabled || !!menuDisabled || !items.length;
  const main = { borderTopRightRadius: 0, borderBottomRightRadius: 0 };
  const more = { borderTopLeftRadius: 0, borderBottomLeftRadius: 0 };
  return (
    <span ref={root} style={{ position: "relative", display: "inline-flex", gap: "1px", verticalAlign: "top", ...style }}>
      <Key tone={tone} disabled={disabled} title={title} onClick={onClick} style={main} faceStyle={main}>{children}</Key>
      <Key tone={tone} disabled={offMenu} held={open} title="More options" pad="6px 6px" onClick={() => setOpen(o => !o)} style={more} faceStyle={more}>
        <span aria-hidden="true" style={{ fontSize: "9px", lineHeight: "13.2px" }}>▾</span>
      </Key>
      {open ? (
        <div style={{ position: "absolute", top: "calc(100% + 4px)", [align === "start" ? "left" : "right"]: 0, zIndex: "var(--z-sheet)" }}>
          <MenuSheet items={items} title={menuTitle} minWidth={menuMinWidth} onSelect={label => { setOpen(false); onSelect && onSelect(label); }} />
        </div>
      ) : null}
    </span>
  );
}
