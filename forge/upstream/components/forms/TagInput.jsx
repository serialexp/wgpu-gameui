import React from "react";
import { FIELD_H } from "./wellStyle.js";

export function TagInput({ tags = [], onChange, placeholder = "Add tag…" }) {
  const [draft, setDraft] = React.useState("");
  const [focus, setFocus] = React.useState(false);
  const key = e => {
    if (e.key === "Enter" && draft.trim()) { onChange && onChange(tags.concat([draft.trim()])); setDraft(""); }
    else if (e.key === "Backspace" && !draft && tags.length) onChange && onChange(tags.slice(0, -1));
  };
  return (
    <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: "4px", minHeight: FIELD_H, boxSizing: "border-box", padding: "2px 5px", borderRadius: "var(--radius)",
      background: focus ? "var(--well-focus)" : "var(--well)", border: "1px solid " + (focus ? "var(--accent)" : "var(--well-border)"),
      boxShadow: focus ? "var(--well-focus-ring)" : "var(--well-inset)" }}>
      {tags.map((t, i) => (
        <span key={t + i} style={{ display: "inline-flex", alignItems: "center", gap: "4px", padding: "1px 4px 1px 7px", borderRadius: "var(--radius-pill)", fontSize: "10.5px",
          color: "var(--ink-menu)", background: "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.06))", border: "1px solid rgba(0,0,0,0.55)", boxShadow: "var(--key-inset)" }}>
          {t}
          <span onClick={() => onChange && onChange(tags.filter((_, k) => k !== i))} style={{ display: "flex", alignItems: "center", justifyContent: "center", width: "13px", height: "13px", borderRadius: "7px", fontSize: "11px", color: "var(--ink-glyph)", cursor: "pointer" }}>×</span>
        </span>
      ))}
      <input value={draft} placeholder={placeholder} onChange={e => setDraft(e.target.value)} onKeyDown={key} onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
        style={{ flex: 1, minWidth: "60px", background: "transparent", border: "none", outline: "none", fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)", padding: "0 2px" }} />
    </div>
  );
}
