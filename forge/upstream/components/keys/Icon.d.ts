import * as React from "react";

/** Phosphor icon (phosphoricons.com) via the webfont in tokens/icons.css. Inherits currentColor. */
export interface IconProps {
  /** Phosphor name without prefix, e.g. "play", "folder-open", "magnifying-glass". */
  name: string;
  /** regular (default) · bold (tiny sizes ≤ 11px) · fill (latched/on states). */
  weight?: "regular" | "bold" | "fill";
  /** px or CSS length. Default var(--icon-key) = 14px. */
  size?: number | string;
  style?: React.CSSProperties;
  title?: string;
}

export declare function Icon(props: IconProps): React.JSX.Element;
