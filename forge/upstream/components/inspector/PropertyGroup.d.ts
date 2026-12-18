import * as React from "react";

/** 21px collapsible group header for inspector sections. */
export interface PropertyGroupProps {
  title: string;
  summary?: React.ReactNode;
  defaultOpen?: boolean;
  children?: React.ReactNode;
}

export declare function PropertyGroup(props: PropertyGroupProps): React.JSX.Element;
