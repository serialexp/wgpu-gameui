import React from "react";
import { renderGlyph } from "./Icon.jsx";
import { Key } from "./Key.jsx";

// Square glyph key. size 24 toolbar · 17 dock header / inline · 18 status toggle.
export function IconKey({ glyph, size = 24, tone = "default", held, hollow, disabled, travel, title, onClick }) {
  const fs = size >= 24 ? 12 : size >= 18 ? 11 : 10;
  return (
    <Key tone={tone} held={held} hollow={hollow} disabled={disabled} travel={travel} size={size} fontSize={fs} title={title} onClick={onClick}>
      {renderGlyph(glyph)}
    </Key>
  );
}
