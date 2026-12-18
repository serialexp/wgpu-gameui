// Port of components/layout/placement.js (Forge DS snapshot 1797569150-6948).
//
// Anchored sheets go where the space is. The anchor is the sheet's positioned parent.
// axis "y" (dropdowns, combo lists, menubar menus): open below; if it doesn't fit below and there
//   is more room above, open above. If neither side fits, take the larger side and scroll.
//   Nudged horizontally to stay EDGE px inside the window.
// axis "x" (submenus): open right; flip left under the same rule; slide up to stay on screen.
// Decided on open, re-evaluated on resize/scroll. No animation — the sheet just appears there.

import { type Accessor, createEffect, createSignal, onCleanup } from "solid-js";
import type { SxStyle } from "../foundation/sx.ts";

const EDGE = 8; // px kept clear of the window edge

export interface PlacementOptions {
  axis?: "x" | "y";
  gap?: number;
  offset?: number;
}

export type PlacementSide = "up" | "down" | "left" | "right";

type Placement =
  | { up: boolean; dx: number; max: number | null }
  | { flip: boolean; dy: number; max: number | null };

/**
 * `open` and `options` may be values or accessors (upstream re-places when
 * either changes). Returns the sheet's ref setter, its style (React form, for
 * `sx`) and the side it opened to (null while closed or unplaced).
 */
export function useSheetPlacement(
  open: boolean | Accessor<boolean>,
  options: PlacementOptions | Accessor<PlacementOptions> = {},
): [(el: HTMLElement) => void, Accessor<SxStyle>, Accessor<PlacementSide | null>] {
  const isOpen = typeof open === "function" ? open : () => open;
  const opts = typeof options === "function" ? options : () => options;
  const [sheet, setSheet] = createSignal<HTMLElement>();
  const [p, setP] = createSignal<Placement | null>(null);

  createEffect(() => {
    if (!isOpen()) {
      setP(null);
      return;
    }
    const { axis = "y", gap = 3, offset = 0 } = opts();
    const s = sheet();
    const place = () => {
      const a = s?.parentElement;
      if (!s || !a) return;
      const r = a.getBoundingClientRect();
      const h = s.scrollHeight;
      const w = s.offsetWidth;
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      if (axis === "y") {
        const below = vh - r.bottom - gap - EDGE;
        const above = r.top - gap - EDGE;
        const up = h > below && above > below;
        const room = up ? above : below;
        const dx = Math.max(Math.min(0, vw - EDGE - (r.left + w)), EDGE - r.left);
        setP({ up, dx, max: h > room ? Math.max(room, 66) : null });
      } else {
        const right = vw - r.right - gap - EDGE;
        const left = r.left - gap - EDGE;
        const flip = w > right && left > right;
        const top = r.top + offset;
        const dy = Math.max(Math.min(0, vh - EDGE - (top + h)), EDGE - top);
        setP({ flip, dy, max: h > vh - 2 * EDGE ? vh - 2 * EDGE : null });
      }
    };
    place();
    window.addEventListener("resize", place);
    window.addEventListener("scroll", place, true);
    onCleanup(() => {
      window.removeEventListener("resize", place);
      window.removeEventListener("scroll", place, true);
    });
  });

  const style = (): SxStyle => {
    const { axis = "y", gap = 3, offset = 0 } = opts();
    const placed = p();
    const scroll: SxStyle =
      placed?.max != null ? { maxHeight: `${placed.max}px`, overflowY: "auto", scrollbarWidth: "thin" } : {};
    const visibility = placed ? "visible" : "hidden";
    if (axis === "y") {
      const y = placed && "up" in placed ? placed : null;
      const dx = y ? y.dx : 0;
      return {
        position: "absolute",
        [y?.up ? "bottom" : "top"]: `calc(100% + ${gap}px)`,
        marginLeft: `${dx}px`,
        marginRight: `${-dx}px`,
        visibility,
        ...scroll,
      };
    }
    const x = placed && "flip" in placed ? placed : null;
    return {
      position: "absolute",
      top: `${offset + (x ? x.dy : 0)}px`,
      [x?.flip ? "right" : "left"]: "100%",
      [x?.flip ? "marginRight" : "marginLeft"]: `${gap}px`,
      visibility,
      ...scroll,
    };
  };

  const side = (): PlacementSide | null => {
    const placed = p();
    if (!placed) return null;
    if ("up" in placed) return placed.up ? "up" : "down";
    return placed.flip ? "left" : "right";
  };

  return [setSheet, style, side];
}
