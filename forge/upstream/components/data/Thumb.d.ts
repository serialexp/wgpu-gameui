import * as React from "react";

/** Leading row visual (image / monogram / swatch / glyph / empty slot) that sits where a glyph would. */
export interface ThumbProps {
  /** Image URL — cover-cropped. Wins over everything else. */
  src?: string;
  /** Sample paint (CSS background) standing in for an image. */
  fill?: string;
  /** Solid swatch — materials, layers, tags. */
  color?: string;
  /** Monogram source: initials on a plate whose hue is hashed from the name (stable per item). */
  name?: string;
  glyph?: string;
  /** Force the hatched empty slot ("an image goes here"). Also the fallback when nothing else is given. */
  slot?: boolean;
  /** px. 14 in 22px rows, 26 in two-line rows. Default 14. */
  size?: number;
  /** "cover" crops photos edge-to-edge; "contain" sits a transparent icon on a raised plate. Default "cover". */
  fit?: "cover" | "contain";
  round?: boolean;
  /** Darkens the edge to sit on an accent row. */
  selected?: boolean;
  title?: string;
}

export declare function Thumb(props: ThumbProps): React.JSX.Element;
