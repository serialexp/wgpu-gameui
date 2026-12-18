// Port of components/forms/TextField.jsx (Forge DS snapshot 1797569150-6948).

import { createSignal, type JSX, mergeProps, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FieldLabel } from "./FieldLabel.tsx";
import { keepControlled, wellStyle } from "./wellStyle.ts";

/** Single-line sunken well input with accent focus ring and danger invalid state. */
export interface TextFieldProps {
  label?: string;
  /** Controlled: the field shows this, whatever is typed, until the owner changes it. */
  value?: string;
  /** Uncontrolled: the starting text, read once. */
  defaultValue?: string;
  onChange?: (v: string) => void;
  placeholder?: string;
  invalid?: boolean;
  error?: string;
  mono?: boolean;
  disabled?: boolean;
}

export function TextField(rawProps: TextFieldProps): JSX.Element {
  const props = mergeProps({ invalid: false, mono: false }, rawProps);
  const [focus, setFocus] = createSignal(false);
  const initial = untrack(() => props.defaultValue) ?? "";
  const bad = () => props.invalid || !!props.error;
  return (
    <label style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
      <Show when={props.label}>
        <FieldLabel>{props.label}</FieldLabel>
      </Show>
      <input
        type="text"
        value={props.value ?? initial}
        placeholder={props.placeholder}
        disabled={props.disabled}
        onInput={(e) => {
          props.onChange?.(e.currentTarget.value);
          keepControlled(e.currentTarget, props.value);
        }}
        onFocus={() => setFocus(true)}
        onBlur={() => setFocus(false)}
        style={sx(wellStyle({ focused: focus(), invalid: bad() }), {
          fontFamily: props.mono ? "var(--font-mono)" : "var(--font-sans)",
          opacity: props.disabled ? 0.5 : 1,
        })}
      />
      <Show when={props.error}>
        <span style={sx({ fontSize: "var(--text-dense)", color: "var(--danger-hint)" })}>{props.error}</span>
      </Show>
    </label>
  );
}
