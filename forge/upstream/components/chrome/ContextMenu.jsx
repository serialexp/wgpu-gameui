import React from "react";
import { MenuSheet } from "./MenuSheet.jsx";

const EDGE = 8;

// Viewport right-click menu. Opens down-right of the cursor; if it would cross the container's
// right/bottom edge it flips so its corner sits at the cursor (up and/or left) — never covering it.
// Closes on Escape, any outside mousedown, and item activation.
export function ContextMenu({ x = 0, y = 0, items, onSelect, onClose, bounds }) {
  const ref = React.useRef(null);
  const [pos, setPos] = React.useState(null);
  React.useEffect(() => {
    const k = e => e.key === "Escape" && onClose && onClose();
    const d = () => onClose && onClose();
    window.addEventListener("keydown", k); window.addEventListener("mousedown", d);
    return () => { window.removeEventListener("keydown", k); window.removeEventListener("mousedown", d); };
  }, [onClose]);
  React.useLayoutEffect(() => {
    const s = ref.current; if (!s) return;
    const par = s.offsetParent;
    const W = bounds ? bounds.width : par ? par.clientWidth : window.innerWidth;
    const H = bounds ? bounds.height : par ? par.clientHeight : window.innerHeight;
    const w = s.offsetWidth, h = s.offsetHeight;
    let l = x + w > W - EDGE ? x - w : x, t = y + h > H - EDGE ? y - h : y;
    l = Math.max(EDGE, Math.min(l, W - w - EDGE)); t = Math.max(EDGE, Math.min(t, H - h - EDGE));
    setPos({ l, t });
  }, [x, y, items, bounds]);
  return <MenuSheet sheetRef={ref} items={items} onSelect={l => { onSelect && onSelect(l); onClose && onClose(); }}
    style={{ position: "absolute", left: (pos ? pos.l : x) + "px", top: (pos ? pos.t : y) + "px", visibility: pos ? "visible" : "hidden" }} />;
}
