import * as React from "react";

export interface HoverRefCard {
  title: React.ReactNode;
  /** Mono caps line under the title, e.g. "Resource · Material". */
  subtitle?: string;
  /** Phosphor name, drawn fill in a small well. */
  icon?: string;
  /** Title + icon + top edge colour. Usually the same as the term's `colour`. */
  colour?: string;
  /** [label, value, tone?] rows. tone: "good" | "bad" | "warn" | "accent". */
  stats?: [string, React.ReactNode, ("good" | "bad" | "warn" | "accent")?][];
  /** StatBar props per row (label, value, max, low, critical, tone, format). */
  meters?: { label: string; value: number; max?: number; low?: number; critical?: number; tone?: string; format?: (v: number) => string }[];
  /** Description. May contain nested HoverRefs. */
  body?: React.ReactNode;
  /** Dim italic flavour / hint line. */
  footer?: React.ReactNode;
}

/** Highlighted inline term (game log, codex, tooltip prose) that opens a stat card on hover. 120ms grace into the card; refs inside a card open child cards and keep ancestors open. Click or Enter pins; Esc closes. */
export interface HoverRefProps {
  children: React.ReactNode;
  /** Standard card layout. */
  card?: HoverRefCard;
  /** Custom card content instead of `card`; a function renders lazily on open. */
  content?: React.ReactNode | (() => React.ReactNode);
  /** Term ink. Use one colour per kind (item, agent, resource). Default --accent-match. */
  colour?: string;
  /** Hover-open delay ms. Default 220. */
  delay?: number;
  /** Card width px. Default 240. */
  width?: number;
  /** Preferred side; flips when there's no room. Default "bottom". */
  side?: "bottom" | "top";
  underline?: "dotted" | "solid" | "dashed" | "none";
  onClick?: (e: React.MouseEvent) => void;
}

export declare function HoverRef(props: HoverRefProps): React.JSX.Element;
