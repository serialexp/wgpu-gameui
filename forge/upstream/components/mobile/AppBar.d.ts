import * as React from "react";

export interface AppBarAction {
  id: string;
  /** Phosphor name ("plus", "magnifying-glass") or any node. */
  glyph: React.ReactNode;
  /** Accessible label + tooltip. */
  label: string;
  onClick?: () => void;
  /** Glyph ink only — cells are never raised. */
  tone?: "default" | "accent" | "danger";
  held?: boolean;
  /** Corner marker, e.g. <StatusDot tone="waiting" size={6} />. */
  dot?: React.ReactNode;
}

/** Touch top app bar (a.k.a. navigation bar, header, title bar). 48pt row + safeTop inset; centred carved title; actions are full-height 48pt cells cut into the bar (seam-divided, sink when pressed). Mobile stand-in for MenuBar / dock header. */
export interface AppBarProps {
  title: React.ReactNode;
  /** Mono line under the title — host, branch, count. */
  subtitle?: React.ReactNode;
  /** Beside the title, e.g. a connection StatusDot. */
  status?: React.ReactNode;
  leading?: AppBarAction[];
  trailing?: AppBarAction[];
  /** OS status-bar / notch inset in pt. Default 0 — pass the platform safe-area top. */
  safeTop?: number;
}

export declare function AppBar(props: AppBarProps): React.JSX.Element;
