import * as React from "react";

/** Static "content goes here" stand-in for images or text. Skeleton is the animated loading state. */
export interface PlaceholderProps {
  kind?: "image" | "text";
  /** Mono caps caption, e.g. "Preview · 320×180". "" hides it on images. */
  label?: string;
  width?: string | number;
  /** Image only. Omit to size by `ratio`. */
  height?: string | number;
  /** Image only. Default "16 / 9". */
  ratio?: string;
  /** Text only. Default 3; last line is short. */
  lines?: number;
  round?: boolean;
}

export declare function Placeholder(props: PlaceholderProps): React.JSX.Element;
