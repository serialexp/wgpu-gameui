// Port of components/layout/focus.js (Forge DS snapshot 1797569150-6948).
//
// Keyboard focus ring. Shown only when focus arrived by keyboard
// (:focus-visible): a click never leaves a ring. Drawn as an outline so it
// never disturbs the key's own inset/drop shadows. fit: undefined = 2px clear
// of the part (default) · "tight" = 1px (keys packed in a strip) · "inset" =
// inside the part (tabs in a clipped bar).

import { type Accessor, createSignal } from "solid-js";
import type { SxStyle } from "../foundation/sx.ts";

export type RingFit = "tight" | "inset";

export interface FocusRingHandlers {
  onFocus: (e: FocusEvent & { currentTarget: Element }) => void;
  onBlur: () => void;
}

export function useFocusRing(): [Accessor<boolean>, FocusRingHandlers] {
  const [ring, setRing] = createSignal(false);
  const onFocus = (e: FocusEvent & { currentTarget: Element }) => {
    let visible = true;
    try {
      visible = e.currentTarget.matches(":focus-visible");
    } catch {
      // A browser without :focus-visible shows the ring, as upstream does.
    }
    setRing(visible);
  };
  return [ring, { onFocus, onBlur: () => setRing(false) }];
}

export function ringStyle(on: boolean, fit?: RingFit): SxStyle {
  if (!on) return { outline: "none" };
  const offset =
    fit === "inset"
      ? "var(--focus-offset-inset)"
      : fit === "tight"
        ? "var(--focus-offset-tight)"
        : "var(--focus-offset)";
  return { outline: "var(--focus-ring)", outlineOffset: offset };
}

export const isActivate = (e: KeyboardEvent) => e.key === "Enter" || e.key === " ";
