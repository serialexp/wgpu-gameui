import * as React from "react";

/** Dirty-state footer (a.k.a. save bar, unsaved-changes bar) for a touch edit pane. Renders nothing while clean; docks Revert + accent Save to the pane bottom when dirty. */
export interface SaveBarProps {
  dirty?: boolean;
  /** Default "Unsaved changes". E.g. "3 changes to Claude · Fable". */
  message?: React.ReactNode;
  onRevert?: () => void;
  onSave?: () => void;
  saving?: boolean;
  /** Home-indicator inset when the bar is the bottom of the screen. */
  safeBottom?: number;
}

export declare function SaveBar(props: SaveBarProps): React.JSX.Element | null;
