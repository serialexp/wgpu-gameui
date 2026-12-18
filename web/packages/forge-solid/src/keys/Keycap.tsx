// Port of components/keys/Keycap.jsx (Forge DS snapshot 1797569150-6948).
//
// Shortcut display. "cap" = raised caps (the key IS the instruction: tooltips, cheat sheets).
// "flat" = mono footnote (menu rows, status bar). Never both in one row.

import { Index, type JSX, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

const FLAT_INK: Record<string, string> = {
  idle: "var(--ink-shortcut)",
  disabled: "var(--ink-disabled-key)",
  tooltip: "var(--ink-tip-hint)",
  accent: "var(--ink-on-accent-2)",
};

/** Shortcut display: raised caps for instructions, flat mono for footnotes. */
export interface KeycapProps {
  keys: string[];
  variant?: "cap" | "flat";
  context?: "idle" | "disabled" | "tooltip" | "accent";
}

const CAP = sx({
  display: "inline-flex",
  alignItems: "center",
  justifyContent: "center",
  minWidth: "18px",
  boxSizing: "border-box",
  padding: "2px 5px 3px",
  borderRadius: "var(--radius)",
  fontFamily: "var(--font-mono)",
  fontSize: "10px",
  lineHeight: 1,
  color: "var(--ink-menu)",
  background: "linear-gradient(180deg, rgba(255,255,255,0.17), rgba(255,255,255,0.06))",
  border: "1px solid rgba(0,0,0,0.6)",
  boxShadow: "inset 0 1px 0 rgba(255,255,255,0.22), 0 1px 0 rgba(0,0,0,0.5)",
});

export function Keycap(props: KeycapProps): JSX.Element {
  const keys = () => props.keys ?? [];
  return (
    <Show
      when={props.variant === "flat"}
      fallback={
        <span style={sx({ display: "inline-flex", alignItems: "center", gap: "var(--gap-chips)" })}>
          <Index each={keys()}>{(k) => <span style={CAP}>{k()}</span>}</Index>
        </span>
      }
    >
      <span
        style={sx({
          fontFamily: "var(--font-mono)",
          fontSize: "10px",
          whiteSpace: "nowrap",
          color: FLAT_INK[props.context ?? "idle"] ?? FLAT_INK.idle,
        })}
      >
        {keys().join(" ")}
      </span>
    </Show>
  );
}
