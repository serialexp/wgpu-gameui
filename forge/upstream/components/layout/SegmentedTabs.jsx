import React from "react";
import { Key } from "../keys/Key.jsx";

// Tabs as latching keys in a well. The active tab is held down.
export function SegmentedTabs({ tabs = [], value, onChange, tabPadding }) {
  const padX = tabPadding != null ? (typeof tabPadding === "number" ? tabPadding + "px" : tabPadding) : "var(--tab-pad-x)";
  return (
    <div style={{ display: "flex", gap: "3px", padding: "2px", borderRadius: "var(--radius-panel)", background: "rgba(0,0,0,0.5)", border: "1px solid var(--well-border)", boxShadow: "inset 0 2px 4px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)" }}>
      {tabs.map(t => {
        const id = t.id || t; const label = t.label || t;
        return <Key key={id} flex hollow held={value === id} pad={"5px " + padX} onClick={() => onChange && onChange(id)}>{label}</Key>;
      })}
    </div>
  );
}
