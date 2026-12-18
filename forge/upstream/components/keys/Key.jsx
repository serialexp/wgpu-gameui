import React from "react";
import { useFocusRing, ringStyle } from "../layout/focus.js";

// The key: a face plate on a plinth. Pressing moves the plinth's bottom padding to the top,
// so the face drops into its own shadow without the footprint moving. No transitions.
function toneStyle(tone, p, h) {
  if (tone === "accent") {
    const k = p ? "-pressed" : h ? "-hover" : "";
    return {
      background: "linear-gradient(180deg, var(--accent-key" + k + "-top), var(--accent-key" + k + "-bottom))",
      border: "1px solid rgba(0,0,0,0.5)",
      boxShadow: p ? "var(--accent-key-inset-pressed)" : "var(--accent-key-inset)",
      color: "var(--ink-on-accent-key)", textShadow: "var(--carve-on-light)", fontWeight: 600,
    };
  }
  if (tone === "danger") {
    const k = p ? "-pressed" : h ? "-hover" : "";
    return {
      background: "linear-gradient(180deg, var(--danger-key" + k + "-top), var(--danger-key" + k + "-bottom))",
      border: "1px solid rgba(0,0,0,0.55)",
      boxShadow: p ? "var(--danger-key-inset-pressed)" : "var(--danger-key-inset)",
      color: "var(--danger-key-ink)",
    };
  }
  if (tone === "latch") {
    return {
      background: p ? "linear-gradient(180deg, var(--accent-latch-top), var(--accent-latch-bottom))" : h ? "var(--key-face-hover)" : "var(--key-face)",
      border: "1px solid " + (p ? "rgba(0,0,0,0.55)" : "var(--key-border)"),
      boxShadow: p ? "var(--key-inset-latched)" : h ? "var(--key-inset-hover)" : "var(--key-inset)",
      color: p ? "var(--ink-on-latch)" : h ? "var(--ink-value)" : "var(--ink-icon)",
    };
  }
  if (tone === "ghost") {
    return {
      background: p ? "rgba(255,255,255,0.04)" : h ? "rgba(255,255,255,0.08)" : "transparent",
      border: "1px solid rgba(0,0,0," + (h || p ? 0.4 : 0.25) + ")",
      boxShadow: p ? "inset 0 1px 2px rgba(0,0,0,0.3)" : h ? "inset 0 1px 0 rgba(255,255,255,0.1)" : "none",
      color: p ? "var(--ink-glyph)" : "var(--ink-cell)",
    };
  }
  if (tone === "sunken") {
    return { background: "rgba(0,0,0,0.45)", border: "1px solid var(--well-border)", boxShadow: "var(--sunken-key-inset)", color: "var(--ink-muted)" };
  }
  return {
    background: p ? "var(--key-face-pressed)" : h ? "var(--key-face-hover)" : "var(--key-face)",
    border: "1px solid " + (p ? "var(--key-border-pressed)" : "var(--key-border)"),
    boxShadow: p ? "var(--key-inset-pressed)" : h ? "var(--key-inset-hover)" : "var(--key-inset)",
    color: p ? "var(--ink-2)" : h ? "var(--ink-max)" : "var(--ink-emph)",
  };
}

export function Key({
  tone = "default", held = false, disabled = false, hollow = false,
  travel, radius, size, width, pad, fontSize = 11, mono = false, block = false, flex = false,
  color, title, onClick, children, style, faceStyle, focusable, ring: ringProp = false,
}) {
  const [hover, setHover] = React.useState(false);
  const [down, setDown] = React.useState(false);
  const [ringF, fp] = useFocusRing();
  const canFocus = !disabled && (focusable != null ? focusable : !!onClick);
  const ring = ringProp || (canFocus && ringF);
  const keyDown = e => {
    if (e.key === " ") { e.preventDefault(); setDown(true); }
    if (e.key === "Enter") { e.preventDefault(); onClick && onClick(); }
  };
  const keyUp = e => { if (e.key === " ") { e.preventDefault(); setDown(false); onClick && onClick(); } };
  const pressed = !disabled && (down || held);
  const hov = !disabled && !held && hover;
  const t = travel != null ? travel + "px" : "var(--travel)";
  const r = radius != null ? radius + "px" : "var(--radius)";
  const ts = toneStyle(tone, pressed, hov);
  const plinth = {
    display: block || flex ? "block" : "inline-block", flex: flex ? 1 : undefined, width: width,
    borderRadius: r, background: hollow ? "transparent" : "var(--plinth)",
    paddingTop: pressed ? t : 0, paddingBottom: pressed ? 0 : t,
    cursor: disabled ? "default" : "pointer", userSelect: "none", boxSizing: "border-box",
    opacity: disabled ? 0.45 : 1, verticalAlign: "top", ...ringStyle(ring, hollow ? "tight" : undefined), ...style,
  };
  const face = {
    display: "flex", alignItems: "center", justifyContent: "center", gap: "6px", textAlign: "center",
    fontSize: fontSize + "px", fontWeight: 500, lineHeight: 1.2, whiteSpace: "nowrap",
    padding: pad != null ? pad : size ? 0 : "var(--pad-key)",
    width: size ? size + "px" : undefined, height: size ? size + "px" : undefined,
    boxSizing: "border-box", borderRadius: r, textShadow: "var(--carve)",
    fontFamily: mono ? "var(--font-mono)" : "var(--font-sans)",
    ...ts, ...(held && tone === "default" ? { color: "var(--ink-max)" } : null),
    ...(color ? { color } : null), ...faceStyle,
  };
  return (
    <span style={plinth} title={title}
      tabIndex={canFocus ? 0 : undefined} role={canFocus ? "button" : undefined} aria-pressed={canFocus && held ? true : undefined} aria-disabled={disabled || undefined}
      onFocus={canFocus ? fp.onFocus : undefined} onBlur={canFocus ? e => { fp.onBlur(e); setDown(false); } : undefined}
      onKeyDown={canFocus ? keyDown : undefined} onKeyUp={canFocus ? keyUp : undefined}
      onMouseDown={() => !disabled && setDown(true)} onMouseUp={() => setDown(false)}
      onMouseEnter={() => setHover(true)} onMouseLeave={() => { setHover(false); setDown(false); }}
      onClick={disabled ? undefined : onClick}>
      <span style={face}>{children}</span>
    </span>
  );
}
