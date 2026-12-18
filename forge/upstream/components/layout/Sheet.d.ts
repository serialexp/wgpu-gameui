import * as React from "react";

/** Static raised surface — Modal's chrome without backdrop, trap or drag. For sign-in, first-run, empty-state and landing screens. */
export interface SheetProps {
  title?: React.ReactNode;
  /** Glyph-ink lede under the title. */
  description?: React.ReactNode;
  /** Body — fields, lists, anything. Stacked with a 10px gap. */
  children?: React.ReactNode;
  /** Footer keys, right-aligned. Order: secondary … primary last. */
  actions?: React.ReactNode;
  /** Footer left side — links, version, status. */
  meta?: React.ReactNode;
  /** px number or CSS length. Default 340. */
  width?: number | string;
  /** StatusIcon beside the title. */
  tone?: "info" | "ok" | "warn" | "error";
  /** Custom mark instead of the tone glyph (e.g. a Thumb or logo). */
  icon?: React.ReactNode;
  /** Fill the parent and position the sheet in it (scrolls if taller). Default false — sheet sits inline. */
  center?: boolean;
  /** With center: vertical placement. Default "center". */
  align?: "center" | "start";
  /** Enter in a single-line input calls this. Pass the primary action's handler. */
  onSubmit?: () => void;
  /** Advanced — used by Modal to layer behaviour on the surface. */
  surfaceRef?: React.Ref<HTMLDivElement>;
  role?: string;
  labelId?: string;
  onKeyDown?: (e: React.KeyboardEvent) => void;
  onMouseDown?: (e: React.MouseEvent) => void;
  surfaceProps?: React.HTMLAttributes<HTMLDivElement>;
}

export declare function Sheet(props: SheetProps): React.JSX.Element;
