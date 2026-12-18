// Port of components/inspector/PropertyGroup.jsx (Forge DS snapshot 1797569150-6948).
//
// 21px group header: 7px chevron, mono label, right-aligned summary. Summary must read "—" when mixed.

import { children, createSignal, type JSX, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** 21px collapsible group header for inspector sections. */
export interface PropertyGroupProps {
  title: string;
  summary?: JSX.Element;
  /** Read once. */
  defaultOpen?: boolean;
  children?: JSX.Element;
}

export function PropertyGroup(props: PropertyGroupProps): JSX.Element {
  const [open, setOpen] = createSignal(untrack(() => props.defaultOpen ?? true));
  const [h, setH] = createSignal(false);
  const summary = children(() => props.summary);
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>
      <div
        onClick={() => setOpen(!open())}
        onMouseEnter={() => setH(true)}
        onMouseLeave={() => setH(false)}
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "6px",
          height: "var(--h-panel-row)",
          padding: "0 3px",
          cursor: "pointer",
          userSelect: "none",
          background: h() ? "rgba(255,255,255,0.05)" : "transparent",
          boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45)",
        })}
      >
        <span
          style={sx({
            fontSize: "7px",
            color: "var(--ink-body-2)",
            display: "inline-block",
            transform: open() ? "none" : "rotate(-90deg)",
          })}
        >
          ▾
        </span>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "var(--track-section)",
            textTransform: "uppercase",
            color: "var(--ink-glyph)",
          })}
        >
          {props.title}
        </span>
        {summary() != null ? (
          <span
            style={sx({
              marginLeft: "auto",
              fontFamily: "var(--font-mono)",
              fontSize: "9px",
              color: "var(--ink-disabled)",
            })}
          >
            {summary()}
          </span>
        ) : null}
      </div>
      <Show when={open()}>
        <div style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>{props.children}</div>
      </Show>
    </div>
  );
}
