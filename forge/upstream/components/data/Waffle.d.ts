import * as React from "react";

/** Waffle chart (a.k.a. cell grid, square pie, usage grid): proportional grid of cells with a hover-linked legend. Budgets and composition — context window, disk, memory. */
export interface WaffleProps {
  /** color: any CSS colour — prefer oklch at L≈0.7 so cells sit together. */
  segments: { id: string; label: string; value: number; color: string }[];
  /** Capacity. Default: sum of values. When larger, the remainder shows as empty sockets + a "Free" legend row. */
  total?: number;
  /** Default 100 (each cell = 1%). */
  cells?: number;
  /** Default 10. */
  columns?: number;
  /** Cell px. Default 12. */
  cell?: number;
  /** Default 2. */
  gap?: number;
  /** Default true. */
  legend?: boolean;
  /** Legend value text, e.g. v => (v / 1000).toFixed(1) + "k". */
  format?: (v: number) => string;
  /** Controlled hovered segment id. */
  hovered?: string | null;
  onHover?: (id: string | null) => void;
}

export declare function Waffle(props: WaffleProps): React.JSX.Element;
