import * as React from "react";

/** Grouped container with mono caption. */
export interface PanelProps {
  title?: string;
  aside?: React.ReactNode;
  children?: React.ReactNode;
  gap?: number;
  padding?: number;
  style?: React.CSSProperties;
}

export declare function Panel(props: PanelProps): React.JSX.Element;
