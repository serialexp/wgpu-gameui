// Port of components/forms/FieldLabel.jsx (Forge DS snapshot 1797569150-6948).

import { children, type JSX, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

/** 9px mono caps field label, optional right-aligned readout. */
export interface FieldLabelProps {
  children?: JSX.Element;
  value?: JSX.Element;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

export function FieldLabel(props: FieldLabelProps): JSX.Element {
  const value = children(() => props.value);
  return (
    <span
      style={sx(
        {
          display: "flex",
          justifyContent: "space-between",
          gap: "8px",
          fontFamily: "var(--font-mono)",
          fontSize: "var(--text-caption)",
          letterSpacing: "var(--track-caption)",
          textTransform: "uppercase",
          color: "var(--ink-label)",
        },
        props.style,
      )}
    >
      <span>{props.children}</span>
      <Show when={value() != null}>
        <span style={{ color: "var(--ink-2)" }}>{value()}</span>
      </Show>
    </span>
  );
}
