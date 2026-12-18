import * as React from "react";

/** One horizontally scrolling row of FilterChips (a.k.a. chip rail, filter bar, scope chips). Replaces wrapping chip rows on touch. Optional exclusive "All". */
export interface ChipRailProps {
  items: { id: string; label: React.ReactNode; /** Small square before the label — series colour. */ swatch?: string; /** Mono figure after the label — count, total. */ figure?: React.ReactNode }[];
  /** multi: array of ids ([] = All). single: id or null (= All). */
  value?: string[] | string | null;
  onChange?: (v: any) => void;
  /** Default true. */
  multi?: boolean;
  /** Label of the exclusive first chip; false to omit. Default "All". Selecting every item collapses back to All. */
  all?: string | false;
  /** Side padding in px, also the scroll-snap inset. Default 16. */
  inset?: number;
}

export declare function ChipRail(props: ChipRailProps): React.JSX.Element;
