import * as React from "react";

/** Touch list row (a.k.a. cell, table row, list item). 44pt single-line, 60pt with subtitle; flat on the list floor, darkens while pressed. Use inside ListSection. */
export interface ListRowProps {
  title: React.ReactNode;
  /** Second line — owner · provider · model. Makes the row 60pt and the title semibold. */
  subtitle?: React.ReactNode;
  /** 22px slot: <Thumb size={22} name|color />, or a Phosphor name ("folder-open"). */
  leading?: React.ReactNode;
  /** 10px slot left of everything, e.g. <StatusDot tone="running" size={8} />. Pass null to keep the column empty so titles align. */
  status?: React.ReactNode;
  /** Beside the title, e.g. a DEFAULT Badge. */
  badge?: React.ReactNode;
  /** Right-aligned mono — time, model, count. */
  meta?: React.ReactNode;
  metaTone?: "default" | "warn" | "accent";
  /** "chevron" pushes a step, "check" marks the current pick, or any node. */
  trailing?: "chevron" | "check" | React.ReactNode;
  selected?: boolean;
  disabled?: boolean;
  onClick?: () => void;
  /** Override min height in pt. */
  height?: number;
}

export declare function ListRow(props: ListRowProps): React.JSX.Element;
