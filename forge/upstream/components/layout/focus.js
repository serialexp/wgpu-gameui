import React from "react";

// Keyboard focus ring. Shown only when focus arrived by keyboard (:focus-visible) — a click never
// leaves a ring. Drawn as an outline so it never disturbs the key's own inset/drop shadows.
// fit: undefined = 2px clear of the part (default) · "tight" = 1px (keys packed in a strip) ·
// "inset" = inside the part (tabs in a clipped bar).
export function useFocusRing() {
  const [ring, setRing] = React.useState(false);
  const onFocus = e => { let v = true; try { v = e.currentTarget.matches(":focus-visible"); } catch (_) {} setRing(v); };
  const onBlur = () => setRing(false);
  return [ring, { onFocus, onBlur }];
}

export function ringStyle(on, fit) {
  if (!on) return { outline: "none" };
  const off = fit === "inset" ? "var(--focus-offset-inset)" : fit === "tight" ? "var(--focus-offset-tight)" : "var(--focus-offset)";
  return { outline: "var(--focus-ring)", outlineOffset: off };
}

export const isActivate = e => e.key === "Enter" || e.key === " ";
