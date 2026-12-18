import * as React from "react";

/** Docked tool rail on a viewport edge: latching tools + independent toggles, outward tooltips with shortcuts. */
export interface ToolRailProps {
  tools: { id: string;
  glyph?: string;
  label?: string;
  shortcut?: string;
  /** Latches independently of `value` (e.g. snap). */
  toggle?: boolean;
  disabled?: boolean;
  separator?: boolean }[];
  value?: string;
  onChange?: (id: string) => void;
  toggles?: Record<string, boolean>;
  onToggle?: (id: string, on: boolean) => void;
  /** Which edge of the viewport the rail is docked to. Default "left". */
  edge?: "left" | "right" | "top" | "bottom";
  /** Enables grip drag-to-dock; called live with the nearest edge of the rail's parent. */
  onEdgeChange?: (edge: "left" | "right" | "top" | "bottom") => void;
  grip?: boolean;
  style?: React.CSSProperties;
}

/** flex-direction for the rail's parent so the rail sits on `edge` when rendered first. */
export declare function dockFlow(edge: "left" | "right" | "top" | "bottom"): "row" | "row-reverse" | "column" | "column-reverse";

export declare function ToolRail(props: ToolRailProps): React.JSX.Element;
