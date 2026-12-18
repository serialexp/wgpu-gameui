// Port of components/forms/wellStyle.js (Forge DS snapshot 1797569150-6948).
//
// The well — everything you type or drag into. Focus ring replaces the lit bottom edge.
// Single-line wells are exactly --h-field tall (or --hit-min on touch) so every field lines up.
// multiline (TextArea) keeps its padding and grows with rows.

import type { SxStyle } from "../foundation/sx.ts";

export const FIELD_H = "max(var(--h-field), var(--hit-min))";

export interface WellOptions {
  focused?: boolean;
  invalid?: boolean;
  pad?: string;
  multiline?: boolean;
}

export function wellStyle({ focused = false, invalid = false, pad, multiline = false }: WellOptions = {}): SxStyle {
  return {
    width: "100%",
    boxSizing: "border-box",
    ...(multiline ? { minHeight: "var(--hit-min)" } : { height: FIELD_H }),
    padding: pad || (multiline ? "var(--pad-well)" : "0 7px"),
    borderRadius: "var(--radius)",
    background: focused ? "var(--well-focus)" : "var(--well)",
    border: `1px solid ${invalid ? "var(--danger-ring-edge)" : focused ? "var(--accent)" : "var(--well-border)"}`,
    boxShadow: invalid ? "var(--well-invalid-ring)" : focused ? "var(--well-focus-ring)" : "var(--well-inset)",
    fontFamily: "var(--font-sans)",
    fontSize: "var(--text-body)",
    color: "var(--ink-value)",
    outline: "none",
  };
}

/**
 * React's controlled input, which Solid's `value` binding isn't: Solid writes
 * `value` only when the prop changes, so an owner that keeps its value (a
 * read-only field, a rejected edit) would leave the typed text showing. Call
 * after `onChange`; with `value` undefined the field is uncontrolled.
 */
export function keepControlled(el: HTMLInputElement | HTMLTextAreaElement, value: string | undefined): void {
  if (value !== undefined && el.value !== value) el.value = value;
}
