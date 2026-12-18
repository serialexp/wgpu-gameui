import * as React from "react";

/** Edge dock panel: 24px tab header, 21px zebra rows. */
export interface DockPanelProps {
  tabs: (string | { id: string;
  label: string;
  /** How many items the tab holds — small mono figure after the label. */
  count?: number | string })[];
  value?: string;
  onTab?: (id: string) => void;
  rows?: { glyph?: string;
  label: string;
  meta?: string;
  warn?: boolean;
  mono?: boolean }[];
  children?: React.ReactNode;
  width?: number;
  height?: number;
  onMaximize?: () => void;
  onClose?: () => void;
  style?: React.CSSProperties;
  /** Tab mousedown — host starts a reorder / tear-off drag. */
  onTabDragStart?: (id: string, e: React.MouseEvent) => void;
  /** Tab currently being dragged — dims to 35% in place. */
  draggingTab?: string;
  /** Insertion index for a tab landing in the strip — draws the 2px accent slot line. */
  dropSlot?: number | null;
  /** Pointer is over the body — outlines it as a "dock as tab" target. */
  dropTarget?: boolean;
  /** Something undockable is over this dock — sinks the body and shows this reason. */
  dropRefused?: React.ReactNode;
  /** Body copy when the dock has no tabs. */
  emptyHint?: string;
  dockRef?: React.Ref<HTMLDivElement>;
  /** Space between dock tabs. Default var(--tab-gap) = 2px. */
  tabGap?: number | string;
  /** Left/right inset of the tab strip. Default var(--tab-strip-pad) = 4px. */
  tabInset?: number | string;
  /** Space left/right of each tab label. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
}

export declare function DockPanel(props: DockPanelProps): React.JSX.Element;
