// Port of components/feedback/BusyDots.jsx (Forge DS snapshot 1797569150-6948).
//
// The 0.15s per-dot stagger is load-bearing: without it the dots blink in unison.

import { For, type JSX } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Three staggered pulse dots. */
export type BusyDotsProps = Record<string, never>;

export function BusyDots(): JSX.Element {
  return (
    <span style={sx({ display: "flex", alignItems: "center", gap: "4px" })}>
      <For each={[0, 1, 2]}>
        {(i) => (
          <span
            style={sx({
              display: "block",
              width: "5px",
              height: "5px",
              borderRadius: "3px",
              background: "var(--accent-tick)",
              animation: "var(--motion-pulse)",
              animationDelay: `${i * 0.15}s`,
            })}
          />
        )}
      </For>
    </span>
  );
}
