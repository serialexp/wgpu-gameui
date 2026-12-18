import * as React from "react";

/**
 * Tall well with a drawn scrollbar. Default: 13px gutter column (step keys + raised thumb) — content never goes under it.
 * overlay: 9px thumb floating over the content, always visible. The CONTENT must reserve room for it:
 * ScrollArea sets the CSS variable --scroll-gutter on its scroller (13px for a persistent overlay, 0px otherwise);
 * pad the right edge of rows / right-aligned text by var(--scroll-gutter, 0px). Row backgrounds stay full-bleed.
 * ListView and Tree already do this.
 */
export interface ScrollAreaProps {
  height?: number;
  /** Float a 9px thumb over the content instead of reserving a gutter column. Content pads by --scroll-gutter. */
  overlay?: boolean;
  /** With overlay: hide the thumb when idle, show on scroll/hover. --scroll-gutter becomes 0. Default false — a hidden bar hides that the area scrolls; use only where content is obviously long. */
  fade?: boolean;
  children?: React.ReactNode;
  style?: React.CSSProperties;
}

export declare function ScrollArea(props: ScrollAreaProps): React.JSX.Element;
