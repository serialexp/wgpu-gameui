// Port of components/layout/Panel.jsx (Forge DS snapshot 1797569150-6948).
//
// Grouped container on the app ground. Optional mono caption.

import { children, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

/** Grouped container with mono caption. */
export interface PanelProps {
  title?: string;
  aside?: JSX.Element;
  children?: JSX.Element;
  gap?: number;
  padding?: number;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

export function Panel(rawProps: PanelProps): JSX.Element {
  const props = mergeProps({ gap: 11, padding: 14 }, rawProps);
  const aside = children(() => props.aside);
  return (
    <div
      style={sx(
        {
          display: "flex",
          flexDirection: "column",
          gap: `${props.gap}px`,
          padding: `${props.padding}px`,
          borderRadius: "var(--radius-panel)",
          background: "var(--surface-card)",
          border: "1px solid rgba(0,0,0,0.55)",
          boxShadow: "var(--hi-card)",
        },
        props.style,
      )}
    >
      <Show when={props.title}>
        <div style={sx({ display: "flex", alignItems: "center", gap: "10px" })}>
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "9px",
              letterSpacing: "var(--track-section)",
              textTransform: "uppercase",
              color: "var(--ink-caption)",
            })}
          >
            {props.title}
          </span>
          <Show when={aside()}>
            <span
              style={sx({ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-caption)" })}
            >
              {aside()}
            </span>
          </Show>
        </div>
      </Show>
      {props.children}
    </div>
  );
}
