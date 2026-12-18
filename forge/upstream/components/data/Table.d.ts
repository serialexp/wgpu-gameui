import * as React from "react";

/** Dense sortable table with zebra rows and accent selection. */
export interface TableProps {
  columns: { id: string;
  label: string;
  align?: "left" | "right" | "center";
  width?: string }[];
  rows: { id: string;
  [k: string]: any }[];
  sort?: string;
  onSort?: (id: string) => void;
  selected?: string;
  onSelect?: (id: string) => void;
  render?: (col: any, row: any, selected: boolean) => React.ReactNode;
  /** Controlled hovered row id — link to a chart's hover. */
  hovered?: string | null;
  onHover?: (id: string | null) => void;
}

export declare function Table(props: TableProps): React.JSX.Element;
