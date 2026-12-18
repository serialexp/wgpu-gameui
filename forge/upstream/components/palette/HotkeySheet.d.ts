import * as React from "react";

export interface HotkeyItem {
  /** Passed to onEdit; a setting key when built with fromSchema. */
  id?: string;
  label: string;
  /** ["Ctrl", "S"]. Empty or missing shows "unbound". */
  keys?: string[];
  /** Differs from default — shows the settings dot. */
  changed?: boolean;
  /** Tooltip. */
  hint?: string;
}

export interface HotkeyGroup {
  title: string;
  /** Right-hand tag on the group header, e.g. the Keymap page ("Tools"). */
  scope?: string;
  items: HotkeyItem[];
}

/** Every shortcut on one sheet: grouped columns, filter by name or key, hold a modifier to see what it unlocks, clashes flagged. */
export interface HotkeySheetProps {
  open?: boolean;
  groups?: HotkeyGroup[];
  onClose?: () => void;
  /** Row click → onEdit(id); footer "Edit Keymap…" → onEdit(null). Omit for a read-only sheet. */
  onEdit?: (id: string | null) => void;
  title?: string;
  width?: number;
  /** Position inside the nearest positioned ancestor instead of the window (previews). */
  inline?: boolean;
}

export declare const HotkeySheet: ((props: HotkeySheetProps) => React.JSX.Element | null) & {
  /** Groups from a SettingsPanel schema + values: one group per section of keybind settings. */
  fromSchema(schema: any[], values?: Record<string, any>): HotkeyGroup[];
};
