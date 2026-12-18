import * as React from "react";

/** Section header for settings pages: 28px, mono caps, two-line edge; optional count, right-aligned action keys and a muted description line. */
export interface SettingSectionProps {
  title: React.ReactNode;
  count?: React.ReactNode;
  /** ~18px keys: `<Key tone="ghost" pad="0 8px" faceStyle={{ height: "18px" }}>Add Server</Key>`. */
  action?: React.ReactNode;
  description?: React.ReactNode;
  children?: React.ReactNode;
}
export declare function SettingSection(props: SettingSectionProps): React.JSX.Element;

/** One status line: 6px StatusDot · mono state word in the tone's ink · plain detail. */
export interface SettingStatusProps {
  /** StatusDot tone: ok · waiting · error · off · idle · running. */
  tone?: string; // default "idle"
  label?: React.ReactNode;
  detail?: React.ReactNode;
}
export declare function SettingStatus(props: SettingStatusProps): React.JSX.Element;

/** A label + control cell pair for a SettingList editor (the editor is a 92px | 1fr grid). Errors replace the hint. */
export interface SettingFieldProps {
  label: React.ReactNode;
  hint?: React.ReactNode;
  error?: React.ReactNode | React.ReactNode[];
  children?: React.ReactNode;
}
export declare function SettingField(props: SettingFieldProps): React.JSX.Element;

export interface SettingListItem {
  id: string;
  /** Present (boolean) → the row shows a Switch; false dims the summary to 45%. */
  on?: boolean;
  [key: string]: any;
}

/** Ordered, editable list for a settings page — servers, rules, language servers: order matters (first match wins) and each entry has more fields than one row holds. */
export interface SettingListProps {
  items: SettingListItem[];
  /** The summary column of a collapsed row — typically a title line, a mono detail line and a SettingStatus. */
  renderRow?: (item: SettingListItem, index: number) => React.ReactNode;
  /** The editor body: SettingField pairs. */
  renderEditor?: (item: SettingListItem, index: number) => React.ReactNode;
  /** Id of the entry open for editing (one at a time), or null. */
  editing?: string | null;
  /** Edit key, double-click on a row; called with null by Done when onDone is absent. */
  onEdit?: (id: string | null) => void;
  onDone?: (id: string) => void;
  onRemove?: (id: string) => void;
  onToggle?: (id: string, on: boolean) => void;
  /** Move the entry at `from` to index `to`. Drives the ⠿ drag grip (2px accent slot line) and the editor's ▲ ▼ keys. */
  onReorder?: (from: number, to: number) => void;
  numbered?: boolean; // default true
  reorderable?: boolean; // default true
  /** Caps title in the editor header: "editing" by default, e.g. "new server". */
  editTitle?: (item: SettingListItem, index: number) => string;
  /** Mono note in the editor footer: "changes apply as you type" by default. */
  editFooter?: (item: SettingListItem, index: number) => string;
  /** "Remove" by default; "Discard" for an entry that was never saved. */
  removeLabel?: (item: SettingListItem, index: number) => string;
  /** Shown when items is empty — usually an EmptyState. */
  empty?: React.ReactNode;
}
export declare function SettingList(props: SettingListProps): React.JSX.Element;
