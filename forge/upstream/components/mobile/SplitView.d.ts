import * as React from "react";

/** Touch master–detail (a.k.a. split view, list–detail, two-pane). Side by side when the container is ≥ breakpoint; below it, one pane at a time with the detail pushed over the list. Each pane brings its own AppBar. */
export interface SplitViewProps {
  /** List pane — usually AppBar + ListRows. */
  master: React.ReactNode;
  /** Detail pane — AppBar (with a ‹ back cell that only matters when stacked) + content. */
  detail?: React.ReactNode;
  /** Stacked only: detail is pushed over the list. Ignored side by side (detail always shows). */
  showDetail?: boolean;
  /** Default 300. */
  masterWidth?: number | string;
  /** Container width in pt at which panes sit side by side. Default 700. */
  breakpoint?: number;
  /** Side by side with no detail selected. */
  empty?: React.ReactNode;
}

export declare function SplitView(props: SplitViewProps): React.JSX.Element;
