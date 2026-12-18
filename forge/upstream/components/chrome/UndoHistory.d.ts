import * as React from "react";

export interface UndoStep {
  id: string;
  /** Command name, Title Case — same label as the palette: "Move", "Rename", "Paint Tiles". */
  label: string;
  /** Same glyph as the command, if it has one. */
  glyph?: string;
  /** What it acted on: "Bridge_A", "3 objects". */
  target?: string;
  /** Short result: "+2.50 m X", "→ Bridge_Main". */
  summary?: string;
  /** Timestamp (ms or Date). Shown on hover as clock time + relative. */
  t?: number | Date;
  /** Edits the app merged into this step (repeated nudges, a brush stroke). Shown as ×n. */
  n?: number;
}

/** Undo stack for a dock tab: current step, dimmed redo tail, saved point, click or ↑/↓ to jump. Linear — a new edit drops the redo tail. */
export interface UndoHistoryProps {
  steps?: UndoStep[];
  /** Steps applied; 0 = the opened state. Defaults to all. */
  index?: number;
  /** Index the file was last saved at; null when that state is gone from history. */
  savedAt?: number | null;
  /** Jump to an index — the app undoes or redoes until it matches. */
  onJump?: (index: number) => void;
  onClear?: () => void;
  /** Label of row 0. */
  base?: string;
  baseGlyph?: string;
  /** Clock for relative times (tests, previews). */
  now?: number;
  height?: number;
}

export declare function UndoHistory(props: UndoHistoryProps): React.JSX.Element;
