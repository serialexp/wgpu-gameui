// Port of components/layout/Group.jsx (Forge DS snapshot 1797569150-6948).
//
// Collapsible sub-panel with a mono caps header and a right-aligned count/summary.

import { children, createSignal, type JSX, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Collapsible sub-panel. */
export interface GroupProps {
  title: string;
  summary?: JSX.Element;
  /** Read once. Default true. */
  defaultOpen?: boolean;
  children?: JSX.Element;
}

export function Group(props: GroupProps): JSX.Element {
  const [open, setOpen] = createSignal(untrack(() => props.defaultOpen) ?? true);
  const summary = children(() => props.summary);
  return (
    <div
      style={sx({
        borderRadius: "var(--radius-panel)",
        border: "1px solid var(--well-border)",
        background: "rgba(0,0,0,0.22)",
        boxShadow: "inset 0 1px 3px rgba(0,0,0,0.4), 0 1px 0 rgba(255,255,255,0.055)",
      })}
    >
      <div
        onClick={() => setOpen((o) => !o)}
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "7px",
          padding: "6px 9px",
          borderBottom: open() ? "1px solid rgba(0,0,0,0.5)" : "none",
          boxShadow: open() ? "inset 0 -1px 0 rgba(255,255,255,0.045)" : "none",
          cursor: "pointer",
          userSelect: "none",
        })}
      >
        <span
          style={sx({
            fontSize: "7px",
            color: "var(--ink-body-2)",
            display: "inline-block",
            transform: open() ? "rotate(90deg)" : "none",
          })}
        >
          ▸
        </span>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "var(--track-caption)",
            textTransform: "uppercase",
            color: "var(--ink-glyph)",
          })}
        >
          {props.title}
        </span>
        <Show when={summary() != null}>
          <span
            style={sx({ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" })}
          >
            {summary()}
          </span>
        </Show>
      </div>
      <Show when={open()}>
        <div style={sx({ display: "flex", flexDirection: "column", gap: "8px", padding: "9px" })}>{props.children}</div>
      </Show>
    </div>
  );
}
