import * as React from "react";

/** Centered empty message in a well with optional accent action. */
export interface EmptyStateProps {
  glyph?: string;
  title?: string;
  hint?: string;
  action?: string;
  onAction?: () => void;
  height?: number;
}

export declare function EmptyState(props: EmptyStateProps): React.JSX.Element;
