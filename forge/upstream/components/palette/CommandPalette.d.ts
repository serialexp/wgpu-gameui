import * as React from "react";

export interface PaletteCommand {
  id: string;
  /** Title Case, ellipsis if it opens a dialog: "Export Package…" */
  label: string;
  /** Section when the query is empty; right-hand tag when filtering. */
  group?: string;
  glyph?: string;
  /** Shortcut, shown as a flat Keycap: ["Ctrl", "S"] */
  keys?: string[];
  /** One-line description shown in the footer while the row is active. */
  hint?: string;
  /** Extra match terms that aren't in the label. */
  keywords?: string[];
  disabled?: boolean;
  /** Tooltip on a disabled row. */
  reason?: string;
}

/** ⌘K / Ctrl+Shift+P command palette — fuzzy search over every action, keyboard-first. */
export interface CommandPaletteProps {
  open?: boolean;
  commands?: PaletteCommand[];
  /** Command ids shown first under "recent" when the query is empty. */
  recent?: string[];
  onRun?: (id: string) => void;
  onClose?: () => void;
  placeholder?: string;
  width?: number;
  /** Position inside the nearest positioned ancestor instead of the window (previews). */
  inline?: boolean;
}

export declare function CommandPalette(props: CommandPaletteProps): React.JSX.Element | null;
