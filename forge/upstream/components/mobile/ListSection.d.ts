import * as React from "react";

/** Touch list group (a.k.a. section, grouped list). Header + ListRows + optional fold row. */
export interface ListSectionProps {
  title: React.ReactNode;
  /** bar: mono path beside the title. caption: helper text on the right. */
  caption?: React.ReactNode;
  /** e.g. <Thumb size={22} name="gothab" />. */
  leading?: React.ReactNode;
  count?: React.ReactNode;
  /** Right-aligned keys — e.g. a ghost <Key size={32}> “+” to create in this group. Gets ≥6pt clear in a 44pt bar. */
  action?: React.ReactNode;
  /** bar: 44pt opaque sticky project/group header. caption: 28px mono caps header with 10px above (Settings, sheets). Default "bar". */
  variant?: "bar" | "caption";
  /** bar only. Default true. */
  sticky?: boolean;
  /** Fold row after the rows. Hidden when count is 0. */
  fold?: { count: number; open?: boolean; onToggle?: () => void; label?: React.ReactNode; openLabel?: React.ReactNode };
  children?: React.ReactNode;
}

export declare function ListSection(props: ListSectionProps): React.JSX.Element;
