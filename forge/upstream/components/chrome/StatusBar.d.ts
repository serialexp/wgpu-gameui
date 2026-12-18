import * as React from "react";

/** A status zone that opens a drop-up detail sheet when clicked. */
export interface StatusZone {
  id?: string;
  /** What shows in the bar, e.g. "60 fps". */
  content: React.ReactNode;
  /** Drop-up body — usually a <StatusDetail>. Omit for a plain zone. */
  detail?: React.ReactNode;
  title?: string;
}

/** 26px mono status band with latching dock toggles and divided zones; zones with `detail` open drop-ups. */
export interface StatusBarProps {
  toggles?: { id: string;
  glyph: string;
  on?: boolean }[];
  onToggle?: (id: string) => void;
  zones?: (React.ReactNode | StatusZone)[];
  right?: (React.ReactNode | StatusZone)[];
}

export declare function StatusBar(props: StatusBarProps): React.JSX.Element;
