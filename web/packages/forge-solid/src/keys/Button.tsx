// Port of components/keys/Button.jsx (Forge DS snapshot 1797569150-6948).

import { children, type JSX, Show } from "solid-js";
import type { SxStyle } from "../foundation/sx.ts";
import { renderGlyph } from "./Icon.tsx";
import { Key, type KeyTone } from "./Key.tsx";

const TONE: Record<string, KeyTone> = { primary: "accent", default: "default", danger: "danger", ghost: "ghost" };

/** Labelled command key; semantic alias over Key tones. */
export interface ButtonProps {
  variant?: "primary" | "default" | "danger" | "ghost";
  icon?: JSX.Element;
  disabled?: boolean;
  flex?: boolean;
  onClick?: () => void;
  children?: JSX.Element;
  /** React-form style for the plinth, as Key's. */
  style?: SxStyle;
}

export function Button(props: ButtonProps): JSX.Element {
  // Read once: an element prop is built anew on every read.
  const icon = children(() => props.icon);
  return (
    <Key
      tone={TONE[props.variant ?? "default"] ?? "default"}
      disabled={props.disabled}
      flex={props.flex}
      onClick={props.onClick}
      style={props.style}
    >
      <Show when={icon()}>
        <span style={{ "font-size": "12px" }}>{renderGlyph(icon())}</span>
      </Show>
      {props.children}
    </Key>
  );
}
