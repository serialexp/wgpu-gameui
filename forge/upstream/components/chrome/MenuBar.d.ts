import * as React from "react";

/** 26px application menu bar with menu tracking. */
export interface MenuBarProps {
  brand?: string;
  menus: { label: string;
  items: any[] }[];
  document?: string;
  dirty?: boolean;
  onSelect?: (item: string, menu: string) => void;
}

export declare function MenuBar(props: MenuBarProps): React.JSX.Element;
