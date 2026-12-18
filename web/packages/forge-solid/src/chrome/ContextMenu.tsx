// Port of components/chrome/ContextMenu.jsx (Forge DS snapshot 1797569150-6948).
//
// Viewport right-click menu. Opens down-right of the cursor; if it would cross the container's
// right/bottom edge it flips so its corner sits at the cursor (up and/or left) — never covering it.
// Closes on Escape, any outside mousedown, and item activation.

import { createEffect, createSignal, type JSX, onCleanup, onMount } from "solid-js";
import { type MenuItem, MenuSheet } from "./MenuSheet.tsx";

const EDGE = 8;

/** MenuSheet at the cursor; flips up/left at container edges so its corner stays on the cursor. Closes on Escape/outside. */
export interface ContextMenuProps {
  x: number;
  y: number;
  items: MenuItem[];
  onSelect?: (label: string) => void;
  onClose?: () => void;
  /** Default: the positioned parent's size. */
  bounds?: { width: number; height: number };
}

export function ContextMenu(props: ContextMenuProps): JSX.Element {
  let sheet: HTMLDivElement | undefined;
  const [pos, setPos] = createSignal<{ l: number; t: number } | null>(null);
  onMount(() => {
    const k = (e: KeyboardEvent) => {
      if (e.key === "Escape") props.onClose?.();
    };
    const d = () => props.onClose?.();
    window.addEventListener("keydown", k);
    window.addEventListener("mousedown", d);
    onCleanup(() => {
      window.removeEventListener("keydown", k);
      window.removeEventListener("mousedown", d);
    });
  });
  // Upstream's layout effect re-places on x, y, items and bounds.
  createEffect(() => {
    const x = props.x ?? 0;
    const y = props.y ?? 0;
    void props.items;
    const bounds = props.bounds;
    const s = sheet;
    if (!s) return;
    const par = s.offsetParent as HTMLElement | null;
    const W = bounds ? bounds.width : par ? par.clientWidth : window.innerWidth;
    const H = bounds ? bounds.height : par ? par.clientHeight : window.innerHeight;
    const w = s.offsetWidth;
    const h = s.offsetHeight;
    let l = x + w > W - EDGE ? x - w : x;
    let t = y + h > H - EDGE ? y - h : y;
    l = Math.max(EDGE, Math.min(l, W - w - EDGE));
    t = Math.max(EDGE, Math.min(t, H - h - EDGE));
    setPos({ l, t });
  });
  return (
    <MenuSheet
      sheetRef={(el) => {
        sheet = el;
      }}
      items={props.items}
      onSelect={(l) => {
        props.onSelect?.(l);
        props.onClose?.();
      }}
      style={{
        position: "absolute",
        left: `${pos()?.l ?? props.x ?? 0}px`,
        top: `${pos()?.t ?? props.y ?? 0}px`,
        visibility: pos() ? "visible" : "hidden",
      }}
    />
  );
}
