import React from "react";
import { renderGlyph } from "./Icon.jsx";
import { Key } from "./Key.jsx";

const TONE = { primary: "accent", default: "default", danger: "danger", ghost: "ghost" };

export function Button({ variant = "default", icon, children, disabled, flex, onClick, style }) {
  return (
    <Key tone={TONE[variant] || "default"} disabled={disabled} flex={flex} onClick={onClick} style={style}>
      {icon ? <span style={{ fontSize: "12px" }}>{renderGlyph(icon)}</span> : null}
      {children}
    </Key>
  );
}
