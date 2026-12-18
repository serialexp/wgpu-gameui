import * as React from "react";

/** Touch bottom tab bar (a.k.a. bottom navigation, tab bar, dock). The bar IS the keys: N full-width 52pt keys joined by seams; the safeBottom inset below is a dead strip under a seam. Idle keys raised on the bar; active key pressed flush with the bar floor (never below — the bar floats over content), accent ink. 3–5 tabs. */
export interface TabBarProps {
  tabs: { id: string; label: string; glyph: React.ReactNode; /** CountBubble on the glyph. */ badge?: number | string }[];
  value: string;
  onChange?: (id: string) => void;
  /** Home-indicator inset in pt. Default 0 — pass the platform safe-area bottom. */
  safeBottom?: number;
  /** "rail": keys stacked down the left edge for tablet landscape / split view. Default "bar". */
  orientation?: "bar" | "rail";
  /** Rail only: status-bar inset above the first key. */
  safeTop?: number;
  /** Rail only, px. Default 76. */
  width?: number;
}

export declare function TabBar(props: TabBarProps): React.JSX.Element;
