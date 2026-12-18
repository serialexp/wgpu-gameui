import * as React from "react";

/** Fixed-width page strip; ends pinned, gaps engraved. */
export interface PagerProps {
  page: number;
  count: number;
  onChange?: (page: number) => void;
}

export declare function Pager(props: PagerProps): React.JSX.Element;
