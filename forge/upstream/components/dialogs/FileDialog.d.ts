import * as React from "react";

export interface FileEntry {
  name: string;
  kind: "folder" | "file";
  /** Bytes. */
  size?: number;
  /** Epoch ms. */
  modified?: number;
  /** Also implied by a leading dot. Shown at 55% when the Hidden toggle is on. */
  hidden?: boolean;
  /** Thumb props (src / fill / color) — drawn in grid, list and preview. Otherwise a folder or page glyph. */
  thumb?: { src?: string; fill?: string; color?: string };
  /** Folder item count. */
  count?: number;
  /** Extra preview rows, e.g. [["Size", "2048×2048"]]. */
  info?: [string, string][];
  /** Recent entries only: the containing folder. */
  dir?: string[];
}

/** In-app file dialog — open a file, save as, or choose a folder. Places | detail-or-grid listing | preview, typed path, filter, type toggles, hidden toggle, new folder. */
export interface FileDialogProps {
  mode?: "open" | "save" | "folder";
  title?: string;
  /** Listing for a path (segments under the root). Return null while loading, { error } on failure. */
  fs: (path: string[]) => FileEntry[] | null | { error: string };
  initialPath?: string[];
  /** First breadcrumb, e.g. "~" or the project name. */
  rootLabel?: string;
  /** The app's fixed places, top of the Places list. Can't be unpinned. */
  places?: { label: string; path: string[]; glyph?: string }[];
  /** User pins, listed under the fixed places with a ★ (dupes of a fixed place are skipped). ☆ in the toolbar pins, × on hover unpins. */
  favourites?: { path: string[]; label?: string }[];
  onFavouritesChange?: (favs: { path: string[]; label?: string }[]) => void;
  /** Adds a Recent place listing these (each with `dir`). */
  recent?: FileEntry[];
  /** Accepted extensions, e.g. ["lvl", "prefab"]. Those present become type toggles (2–3 chips; 1 = caption; >3 = top 3 + "+N"). */
  accept?: string[];
  defaultName?: string;
  /** Appended on save when missing; shown as a suffix in the name well. */
  saveExt?: string;
  initialView?: "list" | "grid";
  onConfirm?: (r: { path: string[]; name?: string; entry?: FileEntry; replaces?: boolean }) => void;
  onCancel?: () => void;
  onCreateFolder?: (path: string[], name: string) => void;
  width?: number;
  height?: number;
  /** Position over the nearest positioned ancestor instead of the viewport. */
  inline?: boolean;
  /** Clock for "Today / Yesterday" dates. */
  now?: number;
  /** Focus the listing (or the name well when saving) on mount. Default true. */
  autoFocus?: boolean;
}

export declare function FileDialog(props: FileDialogProps): React.JSX.Element;
