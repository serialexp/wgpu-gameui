import * as React from "react";
import { Setting } from "./SettingRow";

export interface SettingsSection {
  title: string;
  settings: Setting[];
  /** Small keys right-aligned in the 28px header (e.g. `<Key tone="ghost" pad="0 8px" faceStyle={{ height: "18px" }}>Add Server</Key>`, or an icon-only `<Key size={18}>` with a `title`; `size` is square, so never put text in it) — sits 5px clear above and below. */
  action?: React.ReactNode;
}

/** What SettingsPanel hands a custom page's `content` and `search`. */
export interface SettingsPageContext {
  /** Jump to a tab and page; clears the search. */
  go: (tabId: string, pageId?: string) => void;
  /** The live search, trimmed and lower-cased ("" when not searching). */
  query: string;
  values: Record<string, any>;
  onChange?: (key: string, value: any) => void;
}

export interface SettingsPage {
  id: string;
  label: string;
  glyph?: string;
  /** Typed rows. Omit when the page has `content`. */
  sections?: SettingsSection[];
  /** A custom body under the page title — SettingSection + SettingList, a status readout. Replaces `sections`. */
  content?: React.ReactNode | ((ctx: SettingsPageContext) => React.ReactNode);
  /** Custom page: how many of its values differ from default (nav count, tab dot, footer total). */
  changed?: number;
  /** Custom page: shows Restore Defaults (enabled while `changed` > 0). */
  onRestore?: () => void;
  /** Custom page: overrides when Restore Defaults is disabled (default: `changed` is 0) — when it resets only part of the page. */
  restoreOff?: boolean;
  /** Tooltip on Restore Defaults, e.g. "Turns every built-in back on. Your servers are kept." */
  restoreTitle?: string;
  /** Replaces the nav count with a word, e.g. "1 down". */
  badge?: React.ReactNode;
  badgeTone?: "changed" | "danger" | "warn" | "muted";
  /** Custom page: its search hits — `count` adds to the total, `content` renders under a "Tab › Page" header. */
  search?: (query: string, ctx: SettingsPageContext) => { count: number; content: React.ReactNode } | null;
  /** Custom page: extra words that match the page itself (shown as an "Open <Page> ›" key). */
  keywords?: string[];
  /** Footer text while this page is open: "kept on server leviticus · ~/.config/app/server.toml". Plain paths get "saved to". */
  file?: string;
}
export interface SettingsTab { id: string; label: string; pages: SettingsPage[] }

/** Schema-driven settings window: top tabs · vertical page tabs · typed SettingRows or custom pages · cross-tab search. */
export interface SettingsPanelProps {
  schema: SettingsTab[];
  /** Current values keyed by Setting.key. Missing keys read as the setting's default. */
  values?: Record<string, any>;
  onChange?: (key: string, value: any) => void;
  tab?: string;
  onTab?: (id: string) => void;
  /** Controlled page per tab: { [tabId]: pageId }. */
  page?: Record<string, string>;
  onPage?: (tabId: string, pageId: string) => void;
  /** Controlled search text (raw, as typed). */
  query?: string;
  onQuery?: (q: string) => void;
  onClose?: () => void;
  /** Where settings persist — shown in the footer: "~/.forge/editor.toml" */
  file?: string;
  /** Fill the parent with no border or shadow — for a FloatingWindow (flush) or an OS window body. width/height are ignored. */
  frameless?: boolean;
  width?: number;
  height?: number;
  navWidth?: number;
  /** Filesystem for path settings' … key — the FileDialog opens over the panel. Omit and the key is disabled. */
  fs?: (path: string[]) => any;
  /** First breadcrumb; "~" writes values as "~/a/b", anything else as "/a/b". */
  rootLabel?: string;
  places?: { label: string; path: string[]; glyph?: string }[];
  favourites?: { path: string[]; label?: string }[];
  onFavouritesChange?: (favs: { path: string[]; label?: string }[]) => void;
}

export declare function SettingsPanel(props: SettingsPanelProps): React.JSX.Element;
