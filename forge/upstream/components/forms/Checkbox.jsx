import React from "react";
import { Key } from "../keys/Key.jsx";
import { useFocusRing } from "../layout/focus.js";

// A 13px key. On = accent + ✓. Mixed = default tone + "–" (never accent). Off = socket (no plinth, lit rim).
// The row takes focus; the ring is drawn on the box. Space toggles.
// Touch: the row grows to --hit-min tall; the box stays 13 — tap area, not drawing, gets bigger.
export function Checkbox({ checked = false, mixed = false, label, onChange, disabled }) {
  const tone = mixed ? "default" : checked ? "accent" : "sunken";
  const [ring, fp] = useFocusRing();
  const [hov, setHov] = React.useState(false);
  const off = !checked && !mixed;
  const socket = off ? { background: hov && !disabled ? "var(--socket-fill-hover)" : "var(--socket-fill)", border: "1px solid var(--socket-border)",
    boxShadow: "var(--socket-inset), " + (hov && !disabled ? "var(--socket-rim-hover)" : "var(--socket-rim)") } : null;
  const toggle = () => !disabled && onChange && onChange(!checked);
  return (
    <span onClick={toggle} tabIndex={disabled ? -1 : 0} role="checkbox" aria-checked={mixed ? "mixed" : checked} aria-disabled={disabled || undefined}
      onKeyDown={e => { if (e.key === " ") { e.preventDefault(); toggle(); } }} {...fp} onMouseEnter={() => setHov(true)} onMouseLeave={() => setHov(false)}
      style={{ display: "inline-flex", alignItems: "center", gap: "8px", minHeight: "var(--hit-min)", minWidth: "var(--hit-min)", cursor: disabled ? "default" : "pointer", userSelect: "none", opacity: disabled ? 0.45 : 1, outline: "none" }}>
      <Key tone={tone} hollow={off} size={13} pad="0" fontSize={10} ring={ring && !disabled} faceStyle={{ fontWeight: 700, ...socket }}>{mixed ? "–" : checked ? "✓" : ""}</Key>
      {label ? <span style={{ fontSize: "var(--text-body)", color: checked || mixed ? "var(--ink-menu)" : "var(--ink-chip)" }}>{label}</span> : null}
    </span>
  );
}
