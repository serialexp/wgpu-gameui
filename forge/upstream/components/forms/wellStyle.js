// The well — everything you type or drag into. Focus ring replaces the lit bottom edge.
// Single-line wells are exactly --h-field tall (or --hit-min on touch) so every field lines up.
// multiline (TextArea) keeps its padding and grows with rows.
export const FIELD_H = "max(var(--h-field), var(--hit-min))";
export function wellStyle({ focused = false, invalid = false, pad, multiline = false } = {}) {
  return {
    width: "100%", boxSizing: "border-box", ...(multiline ? { minHeight: "var(--hit-min)" } : { height: FIELD_H }), padding: pad || (multiline ? "var(--pad-well)" : "0 7px"), borderRadius: "var(--radius)",
    background: focused ? "var(--well-focus)" : "var(--well)",
    border: "1px solid " + (invalid ? "var(--danger-ring-edge)" : focused ? "var(--accent)" : "var(--well-border)"),
    boxShadow: invalid ? "var(--well-invalid-ring)" : focused ? "var(--well-focus-ring)" : "var(--well-inset)",
    fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)", outline: "none",
  };
}
