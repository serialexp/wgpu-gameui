// Port of components/forms/ProgressBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Determinate fill, or indeterminate: a 34% sweep stepped from a 120ms clock (not a CSS animation).

import { createEffect, createSignal, type JSX, onCleanup, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FieldLabel } from "./FieldLabel.tsx";

/** 7px sunken bar; determinate fill or stepped indeterminate sweep. */
export interface ProgressBarProps {
  label?: string;
  value?: number;
  indeterminate?: boolean;
}

export function ProgressBar(props: ProgressBarProps): JSX.Element {
  const [tick, setTick] = createSignal(0);
  createEffect(() => {
    if (!props.indeterminate) return;
    const id = setInterval(() => setTick((t) => t + 1), 120);
    onCleanup(() => clearInterval(id));
  });
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "6px" })}>
      <Show when={props.label}>
        <FieldLabel value={props.indeterminate ? null : `${Math.round((props.value || 0) * 100)}%`}>
          {props.label}
        </FieldLabel>
      </Show>
      <div
        style={sx({
          position: "relative",
          height: "7px",
          borderRadius: "var(--radius)",
          background: "rgba(0,0,0,0.55)",
          border: "1px solid var(--edge-hard)",
          boxShadow: "inset 0 2px 4px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.06)",
          overflow: "hidden",
        })}
      >
        <Show
          when={props.indeterminate}
          fallback={
            <div
              style={sx({
                position: "absolute",
                left: 0,
                top: 0,
                bottom: 0,
                width: `${(props.value || 0) * 100}%`,
                background: "linear-gradient(180deg, var(--accent-progress-top), var(--accent-progress-bottom))",
                boxShadow: "inset 0 1px 0 rgba(255,255,255,0.35)",
              })}
            />
          }
        >
          <div
            style={sx({
              position: "absolute",
              top: 0,
              bottom: 0,
              width: "34%",
              left: `${((tick() * 3) % 134) - 34}%`,
              background: "linear-gradient(90deg, transparent, var(--accent-sweep), transparent)",
              opacity: 0.85,
            })}
          />
        </Show>
      </div>
    </div>
  );
}
