import * as React from "react";

export type CodeLanguage = "rust" | "lua" | "wgsl" | "js" | "ts" | "json" | "plain";
export type CodeMark = "error" | "warning" | "info" | "added" | "removed";

/** Read-only highlighted code with a sticky line-number gutter (agent-ui tool-output listing geometry). */
export interface CodeViewProps {
  code?: string;
  language?: CodeLanguage;
  /** Number of the first line, for excerpts ("sed -n 120,160p"). Default 1. */
  start?: number;
  numbers?: boolean;
  /** Soft-wrap long lines instead of scrolling sideways. */
  wrap?: boolean;
  /** Line number → mark; washes the row and tints its number. */
  marks?: Record<number, CodeMark>;
  /** Line number to show as the current line. */
  current?: number;
  /** "dense" 10.5/13 (listings, default) or "body" 12/18 (editor size). */
  size?: "dense" | "body";
  height?: number | string;
  maxHeight?: number | string;
  style?: React.CSSProperties;
}

export declare function CodeView(props: CodeViewProps): React.JSX.Element;
