import * as React from "react";

/** Fills a dock with stacked DockSections — weighted heights, splitters between expanded sections, collapse to header. */
export interface DockStackProps {
  /** DockSection elements. Their weight / fixed / minHeight / defaultCollapsed props are read here. */
  children: React.ReactNode;
  style?: React.CSSProperties;
}

export declare function DockStack(props: DockStackProps): React.JSX.Element;
