import React from "react";

const EDGE = 8; // px kept clear of the window edge

// Anchored sheets go where the space is. The anchor is the sheet's positioned parent.
// axis "y" (dropdowns, combo lists, menubar menus): open below; if it doesn't fit below and there
//   is more room above, open above. If neither side fits, take the larger side and scroll.
//   Nudged horizontally to stay EDGE px inside the window.
// axis "x" (submenus): open right; flip left under the same rule; slide up to stay on screen.
// Decided on open, re-evaluated on resize/scroll. No animation — the sheet just appears there.
export function useSheetPlacement(open, { axis = "y", gap = 3, offset = 0 } = {}) {
  const ref = React.useRef(null);
  const [p, setP] = React.useState(null);
  React.useLayoutEffect(() => {
    if (!open) { setP(null); return; }
    const place = () => {
      const s = ref.current, a = s && s.parentElement;
      if (!s || !a) return;
      const r = a.getBoundingClientRect(), h = s.scrollHeight, w = s.offsetWidth;
      const vw = window.innerWidth, vh = window.innerHeight;
      if (axis === "y") {
        const below = vh - r.bottom - gap - EDGE, above = r.top - gap - EDGE;
        const up = h > below && above > below;
        const room = up ? above : below;
        const dx = Math.max(Math.min(0, vw - EDGE - (r.left + w)), EDGE - r.left);
        setP({ up, dx, max: h > room ? Math.max(room, 66) : null });
      } else {
        const right = vw - r.right - gap - EDGE, left = r.left - gap - EDGE;
        const flip = w > right && left > right;
        const top = r.top + offset;
        const dy = Math.max(Math.min(0, vh - EDGE - (top + h)), EDGE - top);
        setP({ flip, dy, max: h > vh - 2 * EDGE ? vh - 2 * EDGE : null });
      }
    };
    place();
    window.addEventListener("resize", place); window.addEventListener("scroll", place, true);
    return () => { window.removeEventListener("resize", place); window.removeEventListener("scroll", place, true); };
  }, [open, axis, gap, offset]);
  const scroll = p && p.max ? { maxHeight: p.max + "px", overflowY: "auto", scrollbarWidth: "thin" } : {};
  const style = axis === "y"
    ? { position: "absolute", [p && p.up ? "bottom" : "top"]: "calc(100% + " + gap + "px)", marginLeft: (p ? p.dx : 0) + "px", marginRight: -(p ? p.dx : 0) + "px", visibility: p ? "visible" : "hidden", ...scroll }
    : { position: "absolute", top: offset + (p ? p.dy : 0) + "px", [p && p.flip ? "right" : "left"]: "100%", [p && p.flip ? "marginRight" : "marginLeft"]: gap + "px", visibility: p ? "visible" : "hidden", ...scroll };
  return [ref, style, p ? (axis === "y" ? (p.up ? "up" : "down") : (p.flip ? "left" : "right")) : null];
}
