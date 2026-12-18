import * as React from "react";

/** Tabs as latching keys in a well. */
export interface SegmentedTabsProps {
  tabs: (string | { id: string;
  label: string })[];
  value?: string;
  onChange?: (id: string) => void;
  /** Space left/right of each label. Default var(--tab-pad-x) = 10px (was 0). */
  tabPadding?: number | string;
}

export declare function SegmentedTabs(props: SegmentedTabsProps): React.JSX.Element;
