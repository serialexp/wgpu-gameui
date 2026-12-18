import * as React from "react";

/** Non-modal, draggable, resizable tool window floating over the viewport; shades to its title bar. */
export interface FloatingWindowProps {
  title: React.ReactNode;
  children?: React.ReactNode;
  /** Right-aligned footer keys (Cancel · Apply). */
  footer?: React.ReactNode;
  /** Left footer readout, mono 10px. */
  meta?: React.ReactNode;
  x?: number;
  y?: number;
  width?: number;
  /** Omit to size to content. */
  height?: number;
  minWidth?: number;
  minHeight?: number;
  /** Front-most window. Inactive windows dim their title and shadow. */
  active?: boolean;
  collapsed?: boolean;
  defaultCollapsed?: boolean;
  resizable?: boolean;
  onCollapse?: (collapsed: boolean) => void;
  onClose?: () => void;
  onFocus?: () => void;
  /** "operation" (default): one-off task with a footer, never docks — glass sheet, plain title.
   *  "panel": torn-off dock tab — opaque dock surface, title drawn as a tab chip with ⠿ grip. */
  kind?: "operation" | "panel";
  /** Operation window dragged over a dock — not-allowed cursor. */
  refusing?: boolean;
  /** Host-driven drag look (torn-off tab following the pointer). */
  live?: boolean;
  /** Pointer is over a valid dock target — window goes translucent. */
  docking?: boolean;
  /** No body padding/gap — for dock panel content (zebra rows). */
  flush?: boolean;
  /** Shows a title-bar key that returns the window to its dock. */
  onDock?: () => void;
  /** Glyph for the dock key — ◧ left, ◨ right, ▤ bottom. */
  dockGlyph?: string;
  onMove?: (p: { x: number; y: number }, e: MouseEvent) => void;
  onDragEnd?: (p: { x: number; y: number }, e: MouseEvent) => void;
  onResize?: (s: { w: number; h: number }) => void;
  style?: React.CSSProperties;
}

export declare function FloatingWindow(props: FloatingWindowProps): React.JSX.Element;
