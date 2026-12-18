// Port of components/forms/Checkbox.jsx (Forge DS snapshot 1797569150-6948).
//
// A 13px key. On = accent + ✓. Mixed = default tone + "–" (never accent). Off = socket (no plinth, lit rim).
// The row takes focus; the ring is drawn on the box. Space toggles.
// Touch: the row grows to --hit-min tall; the box stays 13 — tap area, not drawing, gets bigger.

import { children, createSignal, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Key, type KeyTone } from "../keys/Key.tsx";
import { useFocusRing } from "../layout/focus.ts";

/** 13px key checkbox; accent+✓ on, sunken off, default+– mixed. */
export interface CheckboxProps {
  checked?: boolean;
  mixed?: boolean;
  label?: JSX.Element;
  onChange?: (checked: boolean) => void;
  disabled?: boolean;
}

export function Checkbox(rawProps: CheckboxProps): JSX.Element {
  const props = mergeProps({ checked: false, mixed: false }, rawProps);
  const [ring, fp] = useFocusRing();
  const [hov, setHov] = createSignal(false);
  const label = children(() => props.label);
  const off = () => !props.checked && !props.mixed;
  const tone = (): KeyTone => (props.mixed ? "default" : props.checked ? "accent" : "sunken");
  const socket = (): SxStyle | null => {
    if (!off()) return null;
    const h = hov() && !props.disabled;
    return {
      background: h ? "var(--socket-fill-hover)" : "var(--socket-fill)",
      border: "1px solid var(--socket-border)",
      boxShadow: `var(--socket-inset), ${h ? "var(--socket-rim-hover)" : "var(--socket-rim)"}`,
    };
  };
  const toggle = () => {
    if (!props.disabled) props.onChange?.(!props.checked);
  };
  return (
    <span
      onClick={toggle}
      tabIndex={props.disabled ? -1 : 0}
      role="checkbox"
      aria-checked={props.mixed ? "mixed" : props.checked}
      aria-disabled={props.disabled || undefined}
      onKeyDown={(e) => {
        if (e.key === " ") {
          e.preventDefault();
          toggle();
        }
      }}
      onFocus={fp.onFocus}
      onBlur={fp.onBlur}
      onMouseEnter={() => setHov(true)}
      onMouseLeave={() => setHov(false)}
      style={sx({
        display: "inline-flex",
        alignItems: "center",
        gap: "8px",
        minHeight: "var(--hit-min)",
        minWidth: "var(--hit-min)",
        cursor: props.disabled ? "default" : "pointer",
        userSelect: "none",
        opacity: props.disabled ? 0.45 : 1,
        outline: "none",
      })}
    >
      <Key
        tone={tone()}
        hollow={off()}
        size={13}
        pad="0"
        fontSize={10}
        ring={ring() && !props.disabled}
        faceStyle={{ fontWeight: 700, ...socket() }}
      >
        {props.mixed ? "–" : props.checked ? "✓" : ""}
      </Key>
      <Show when={label()}>
        <span
          style={sx({
            fontSize: "var(--text-body)",
            color: props.checked || props.mixed ? "var(--ink-menu)" : "var(--ink-chip)",
          })}
        >
          {label()}
        </span>
      </Show>
    </span>
  );
}
