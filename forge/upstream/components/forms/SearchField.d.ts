import * as React from "react";

/** ⌕ well with ghost clear key; optional in-well scope key (Projects ▾ / Disk) that opens a small sheet. */
export interface SearchFieldProps {
  value?: string;
  onChange?: (v: string) => void;
  /** Default: "Search <scope>…" with scopes, else "Filter". */
  placeholder?: string;
  /** Search targets. Shows a scope key inside the well instead of the ⌕ glyph. */
  scopes?: { id: string; label: string; hint?: string; disabled?: boolean }[];
  scope?: string;
  onScope?: (id: string) => void;
}

export declare function SearchField(props: SearchFieldProps): React.JSX.Element;
