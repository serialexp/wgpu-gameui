import * as React from "react";

/** Collapsible sub-panel. */
export interface GroupProps {
  title: string;
  summary?: React.ReactNode;
  defaultOpen?: boolean;
  children?: React.ReactNode;
}

export declare function Group(props: GroupProps): React.JSX.Element;
