import * as React from "react";
import { CodeLanguage } from "./CodeView";

export interface CodeDiagnostic {
  /** 1-based line. */
  line: number;
  /** 1-based start column. */
  col?: number;
  /** 1-based exclusive end column; defaults to the end of the word at col. */
  end?: number;
  severity?: "error" | "warning" | "info";
  message: string;
  /** Short code shown before the message: "E0425". */
  code?: string;
}

export interface CodeCompletion {
  label: string;
  kind?: "function" | "keyword" | "type" | "field" | "constant" | "variable";
  /** Right-aligned hint: a signature or type. */
  detail?: string;
}

/** Syntax-highlighted source editor: gutter, current line, auto-indent, auto-close, diagnostics with squiggles, completion popup, status strip. */
export interface CodeEditorProps {
  value?: string;
  defaultValue?: string;
  onChange?: (value: string) => void;
  language?: CodeLanguage;
  diagnostics?: CodeDiagnostic[];
  /** Extra completion items; language keywords and document identifiers are always offered. */
  completions?: (string | CodeCompletion)[];
  tabSize?: number;
  readOnly?: boolean;
  placeholder?: string;
  /** Default 260. */
  height?: number | string;
  /** Bottom strip: problem counts (click → next), Ln/Col, indent, language. Default true. */
  status?: boolean;
  /** Auto-close brackets and quotes. Default true. */
  autoClose?: boolean;
  style?: React.CSSProperties;
}

export declare function CodeEditor(props: CodeEditorProps): React.JSX.Element;
