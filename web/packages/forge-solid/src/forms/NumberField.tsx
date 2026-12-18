// Port of components/forms/NumberField.jsx (Forge DS snapshot 1797569150-6948).
//
// Numeric well with a 17px stepper column. Two hollow keys at travel 1.
// Touch: --stepper: none hides the column; the value is typed or scrubbed instead.
// The value is an input: type + Enter/blur commits (clamped), ↑/↓ steps (⇧ ×10), Esc reverts.

import { createSignal, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";
import { FieldLabel } from "./FieldLabel.tsx";
import { FIELD_H } from "./wellStyle.ts";

/** Numeric well with a 17px two-key stepper column. */
export interface NumberFieldProps {
  label?: string;
  value?: number;
  step?: number;
  min?: number;
  max?: number;
  precision?: number;
  unit?: string;
  onChange?: (v: number) => void;
}

export function NumberField(rawProps: NumberFieldProps): JSX.Element {
  const props = mergeProps({ value: 0, step: 1, precision: 2 }, rawProps);
  const set = (v: number) =>
    props.onChange?.(Math.min(props.max != null ? props.max : Infinity, Math.max(props.min != null ? props.min : -Infinity, v)));
  const shown = () => Number(props.value).toFixed(props.precision);
  const [draft, setDraft] = createSignal<string | null>(null);
  const commit = () => {
    const d = draft();
    if (d == null) return;
    const n = Number.parseFloat(d);
    if (!Number.isNaN(n)) set(n);
    setDraft(null);
  };
  const key = (e: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
    if (e.key === "Enter") {
      e.preventDefault();
      commit();
      e.currentTarget.blur();
    } else if (e.key === "Escape") {
      setDraft(null);
      e.currentTarget.blur();
    } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      setDraft(null);
      set(props.value + (e.key === "ArrowUp" ? 1 : -1) * props.step * (e.shiftKey ? 10 : 1));
    }
  };
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
      <Show when={props.label}>
        <FieldLabel>{props.label}</FieldLabel>
      </Show>
      <div
        style={sx({
          display: "flex",
          alignItems: "stretch",
          height: FIELD_H,
          boxSizing: "border-box",
          borderRadius: "var(--radius)",
          overflow: "hidden",
          border: "1px solid var(--well-border)",
          boxShadow: "var(--well-inset)",
          background: "var(--well)",
        })}
      >
        <input
          value={draft() ?? shown()}
          inputMode="decimal"
          aria-label={props.label}
          onInput={(e) => setDraft(e.currentTarget.value)}
          onBlur={commit}
          onKeyDown={key}
          onFocus={(e) => e.currentTarget.select()}
          style={sx({
            flex: 1,
            minWidth: 0,
            padding: "0 7px",
            border: "none",
            outline: "none",
            background: "transparent",
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-body)",
            color: "var(--ink-value)",
          })}
        />
        <Show when={props.unit}>
          <span
            style={sx({
              display: "flex",
              alignItems: "center",
              paddingRight: "6px",
              fontFamily: "var(--font-mono)",
              fontSize: "9px",
              color: "var(--ink-dim)",
            })}
          >
            {props.unit}
          </span>
        </Show>
        <span
          style={sx({
            display: "var(--stepper)",
            flexDirection: "column",
            width: "17px",
            borderLeft: "1px solid var(--well-border)",
          })}
        >
          <Key hollow travel={1} pad="0" fontSize={8} block onClick={() => set(props.value + props.step)}>
            ▴
          </Key>
          <Key hollow travel={1} pad="0" fontSize={8} block onClick={() => set(props.value - props.step)}>
            ▾
          </Key>
        </span>
      </div>
    </div>
  );
}
