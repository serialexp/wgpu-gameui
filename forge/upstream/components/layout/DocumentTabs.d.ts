import * as React from "react";

/** 27px document tab strip; active tab lifts flush with content. */
export interface DocumentTabsProps {
  docs: { id: string;
  label: string;
  dirty?: boolean }[];
  value?: string;
  onChange?: (id: string) => void;
  onClose?: (id: string) => void;
  children?: React.ReactNode;
  /** Space between tabs. Default var(--tab-gap) = 2px. */
  gap?: number | string;
  /** Left/right inset of the strip. Default var(--tab-strip-pad) = 4px. */
  inset?: number | string;
  /** Space left/right of each label, inside the tab. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
}

export declare function DocumentTabs(props: DocumentTabsProps): React.JSX.Element;
