import * as React from "react";

export type SettingType = "toggle" | "number" | "slider" | "enum" | "choice" | "text" | "path" | "color" | "keybind";

export interface Setting {
  /** Stable id, e.g. "viewport.fov" — the key in the values object. */
  key: string;
  label: string;
  description?: string;
  type: SettingType;
  default: any;
  /** enum → Dropdown options; choice → SegmentedTabs (≤ 3 options). */
  options?: (string | { value: string; label?: string; disabled?: boolean; reason?: string })[];
  unit?: string;
  min?: number;
  max?: number;
  step?: number;
  precision?: number;
  placeholder?: string;
  mono?: boolean;
  /** Takes effect after restart — adds an amber RESTART tag. */
  restart?: boolean;
  disabled?: boolean;
  reason?: string;
  /** Extra search terms. */
  keywords?: string[];
  /** path only: pick a folder (default) or a file. */
  pathKind?: "folder" | "file";
  /** path + pathKind "file": accepted extensions, e.g. ["png", "psd"]. */
  accept?: string[];
}

/** One typed setting row: label + description left, typed control right, ↺ reset when changed from default. */
export interface SettingRowProps {
  setting: Setting;
  value?: any;
  onChange?: (key: string, value: any) => void;
  /** Search query to highlight in the label. */
  highlight?: string;
  controlWidth?: number;
  /** Filesystem for the path … key (FileDialog contract). Without it — and outside a SettingsPanel with fs — the key is disabled. */
  fs?: (path: string[]) => any;
  /** "~" writes values as "~/a/b"; anything else as "/a/b". */
  rootLabel?: string;
  places?: { label: string; path: string[]; glyph?: string }[];
}

export declare function SettingRow(props: SettingRowProps): React.JSX.Element;
