// Port of components/forms/TextArea.jsx (Forge DS snapshot 1797569150-6948).

import { createSignal, type JSX, mergeProps, Show, untrack } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { FieldLabel } from "./FieldLabel.tsx";
import { keepControlled, wellStyle } from "./wellStyle.ts";

/** Multi-line well. */
export interface TextAreaProps {
  label?: string;
  /** Controlled: the field shows this, whatever is typed, until the owner changes it. */
  value?: string;
  /** Uncontrolled: the starting text, read once. */
  defaultValue?: string;
  onChange?: (v: string) => void;
  rows?: number;
  placeholder?: string;
}

export function TextArea(rawProps: TextAreaProps): JSX.Element {
  const props = mergeProps({ rows: 3 }, rawProps);
  const [focus, setFocus] = createSignal(false);
  const initial = untrack(() => props.defaultValue) ?? "";
  return (
    <label style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
      <Show when={props.label}>
        <FieldLabel>{props.label}</FieldLabel>
      </Show>
      <textarea
        rows={props.rows}
        value={props.value ?? initial}
        placeholder={props.placeholder}
        onInput={(e) => {
          props.onChange?.(e.currentTarget.value);
          keepControlled(e.currentTarget, props.value);
        }}
        onFocus={() => setFocus(true)}
        onBlur={() => setFocus(false)}
        style={sx(wellStyle({ focused: focus(), pad: "6px 7px", multiline: true }), {
          resize: "vertical",
          lineHeight: 1.5,
        })}
      />
    </label>
  );
}
