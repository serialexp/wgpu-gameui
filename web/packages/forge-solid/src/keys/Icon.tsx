// Port of components/keys/Icon.jsx (Forge DS snapshot 1797569150-6948).
//
// Phosphor icon (webfont loaded by styles/icons.css). Inherits colour; size defaults to --icon-key.

import type { JSX } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

export type IconWeight = "regular" | "bold" | "fill";

/** Phosphor icon (phosphoricons.com) via the webfont in styles/icons.css. Inherits currentColor. */
export interface IconProps {
  /** Phosphor name without prefix, e.g. "play", "folder-open", "magnifying-glass". */
  name: string;
  /** regular (default) · bold (tiny sizes ≤ 11px) · fill (latched/on states). */
  weight?: IconWeight;
  /** px or CSS length. Default var(--icon-key) = 14px. */
  size?: number | string;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
  title?: string;
}

export function Icon(props: IconProps): JSX.Element {
  const cls = () => {
    const weight = props.weight ?? "regular";
    return `${weight === "regular" ? "ph" : `ph-${weight}`} ph-${props.name}`;
  };
  const size = () =>
    props.size != null ? (typeof props.size === "number" ? `${props.size}px` : props.size) : "var(--icon-key)";
  return (
    <i
      class={cls()}
      aria-hidden={props.title ? undefined : "true"}
      title={props.title}
      style={sx({ fontSize: size(), lineHeight: 1, display: "inline-flex", fontStyle: "normal" }, props.style)}
    />
  );
}

// Every `glyph`/`icon` prop goes through this. A Phosphor name ("folder-open", "eye:fill", "x:bold") renders the
// icon sized to the surrounding font (1.2em ≈ --icon-key in a 12px key); anything else (a Unicode char, an element) passes through.
const NAME = /^[a-z][a-z0-9-]*(:(regular|bold|fill))?$/;

/** Whether `glyph` is a Phosphor name that `renderGlyph` turns into an `Icon`. */
export function isIconName(glyph: unknown): glyph is string {
  return typeof glyph === "string" && NAME.test(glyph);
}

export function renderGlyph(glyph: JSX.Element, size: number | string = "1.2em"): JSX.Element {
  if (!isIconName(glyph)) return glyph;
  const [name, weight] = glyph.split(":") as [string, IconWeight | undefined];
  return <Icon name={name} weight={weight} size={size} />;
}
