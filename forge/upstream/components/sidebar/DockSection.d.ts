import * as React from "react";

/** Titled, collapsible pane stacked inside a dock — raised 22px header bar, optional recessed toolbar strip. */
export interface DockSectionProps {
  title: React.ReactNode;
  /** Mono count after the title. */
  count?: React.ReactNode;
  /** Right-aligned header keys (IconKey size 17, tone ghost). Clicks don't toggle. */
  actions?: React.ReactNode;
  /** Recessed strip under the header: search, scope, filters. */
  toolbar?: React.ReactNode;
  children?: React.ReactNode;
  /** Supplied by DockStack. */
  collapsed?: boolean;
  onToggle?: () => void;
  /** Supplied by DockStack — drops the top edge on the first section. */
  first?: boolean;
  /** Body scrolls itself (for non-list content). Lists scroll inside ListView. */
  scroll?: boolean;
  /** 10/14px body padding for form content. */
  pad?: boolean;
  /** DockStack: initial share of free height. Default 1. */
  weight?: number;
  /** DockStack: size to content instead of sharing height. */
  fixed?: boolean;
  /** DockStack: min body height in px while expanded. Default 66. */
  minHeight?: number;
  defaultCollapsed?: boolean;
}

export declare function DockSection(props: DockSectionProps): React.JSX.Element;
