import * as React from "react";

/** Full-width tab strip: tabs split the bar equally, active tab raised, others recessed. ←/→ Home/End. */
export interface SpanTabsProps {
  /** `count` = mono meta after the label. `dirty` = accent dot on inactive tabs. `disabled` dims and is skipped by arrows; `reason` is its tooltip. */
  tabs: { id: string; label: string; glyph?: string; count?: number | string; dirty?: boolean; disabled?: boolean; reason?: string }[];
  /** Controlled selection. Omit for uncontrolled (starts on the first tab). */
  value?: string;
  onChange?: (id: string) => void;
  /** Bar height in px. Default 27. */
  height?: number;
  /** Space between tabs. Default var(--tab-gap) = 2px. */
  gap?: number | string;
  /** Left/right inset of the strip. Default var(--tab-strip-pad) = 4px. */
  inset?: number | string;
  /** Space left/right of each label, inside the tab. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
  style?: React.CSSProperties;
}

export declare function SpanTabs(props: SpanTabsProps): React.JSX.Element;
