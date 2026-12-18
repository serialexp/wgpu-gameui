import React from "react";
import { AppBar } from "./AppBar.jsx";

// Touch modal sheet: scrim + raised surface headed by an AppBar. "form" is a centred, top-aligned card
// (tablet); "bottom" rises from the bottom edge with a grabber (phone); "auto" picks by width (≥ 600).
// Multi-step flows swap title/children and pass onBack — the leading cell becomes ‹ instead of ✕.
export function TouchSheet({ open = true, onClose, onBack, title, subtitle, trailing = [], layout = "auto", width = 560, contained = false, safeTop = 0, safeBottom = 0, children }) {
  const ref = React.useRef(null);
  const [wide, setWide] = React.useState(true);
  React.useLayoutEffect(() => {
    if (layout !== "auto" || !ref.current) return;
    const ro = new ResizeObserver(([e]) => setWide(e.contentRect.width >= 600));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, [layout, open]);
  React.useEffect(() => {
    if (!open) return;
    const k = e => { if (e.key === "Escape") (onBack || onClose || (() => {}))(); };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [open, onBack, onClose]);
  if (!open) return null;
  const form = layout === "form" || (layout === "auto" && wide);
  const lead = onBack ? { id: "back", glyph: "caret-left", label: "Back", onClick: onBack } : { id: "close", glyph: "x", label: "Close", onClick: onClose };
  return (
    <div ref={ref} onClick={onClose} style={{ position: contained ? "absolute" : "fixed", inset: 0, zIndex: "var(--z-modal, 50)", background: "rgba(2,3,4,0.62)", display: "flex",
      justifyContent: "center", alignItems: form ? "flex-start" : "flex-end", padding: form ? (safeTop + 72) + "px 16px 24px" : (safeTop + 24) + "px 0 0", boxSizing: "border-box" }}>
      <div role="dialog" aria-modal="true" onClick={e => e.stopPropagation()}
        style={{ width: form ? "min(100%, " + (typeof width === "number" ? width + "px" : width) + ")" : "100%", maxHeight: "100%", display: "flex", flexDirection: "column", overflow: "hidden",
          borderRadius: form ? "10px" : "12px 12px 0 0", background: "var(--surface-dock-opaque)", border: "1px solid #000", borderBottom: form ? "1px solid #000" : "none",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 24px 60px rgba(0,0,0,0.6)" }}>
        {form ? null : <div style={{ height: "14px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center", background: "var(--surface-menubar)" }}>
          <span style={{ width: "36px", height: "4px", borderRadius: "2px", background: "rgba(255,255,255,0.22)", boxShadow: "0 1px 0 rgba(0,0,0,0.6)" }} /></div>}
        <AppBar title={title} subtitle={subtitle} leading={[lead]} trailing={trailing} />
        <div style={{ flex: 1, minHeight: 0, overflow: "auto", paddingBottom: form ? "8px" : (safeBottom + 8) + "px" }}>{children}</div>
      </div>
    </div>
  );
}
