import React from "react";

// Phosphor icon (webfont loaded by tokens/icons.css). Inherits colour; size defaults to --icon-key.
export function Icon({ name, weight = "regular", size, style, title }) {
  const cls = (weight === "regular" ? "ph" : "ph-" + weight) + " ph-" + name;
  return <i className={cls} aria-hidden={title ? undefined : "true"} title={title} style={{ fontSize: size != null ? (typeof size === "number" ? size + "px" : size) : "var(--icon-key)", lineHeight: 1, display: "inline-flex", fontStyle: "normal", ...style }}></i>;
}

// Every `glyph`/`icon` prop goes through this. A Phosphor name ("folder-open", "eye:fill", "x:bold") renders the
// icon sized to the surrounding font (1.2em ≈ --icon-key in a 12px key); anything else (a Unicode char, an element) passes through.
const NAME = /^[a-z][a-z0-9-]*(:(regular|bold|fill))?$/;
export function renderGlyph(g, size = "1.2em") {
  if (typeof g !== "string" || !NAME.test(g)) return g;
  const [name, weight] = g.split(":");
  return <Icon name={name} weight={weight} size={size} />;
}
