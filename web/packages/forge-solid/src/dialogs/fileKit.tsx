// Port of components/dialogs/fileKit.jsx (Forge DS snapshot 1797569150-6948).
//
// Helpers + glyphs for FileDialog. Entries: { name, kind: "folder"|"file", size?, modified?, hidden?, thumb?, count?, info?, dir? }

import { type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Thumb } from "../data/Thumb.tsx";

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

export const extOf = (n: string): string => {
  const i = n.lastIndexOf(".");
  return i > 0 ? n.slice(i + 1).toLowerCase() : "";
};
export const baseOf = (n: string): string => {
  const i = n.lastIndexOf(".");
  return i > 0 ? n.slice(0, i) : n;
};
export const isHidden = (e: FileEntry): boolean => !!e.hidden || e.name.startsWith(".");
export const samePath = (a: readonly string[] | null | undefined, b: readonly string[] | null | undefined): boolean =>
  !!a && !!b && a.length === b.length && a.every((s, i) => s === b[i]);

export function fmtSize(b: number | null | undefined): string {
  if (b == null) return "—";
  if (b < 1024) return `${b} B`;
  if (b < 1048576) return `${(b / 1024).toFixed(b < 10240 ? 1 : 0)} KB`;
  if (b < 1073741824) return `${(b / 1048576).toFixed(1)} MB`;
  return `${(b / 1073741824).toFixed(1)} GB`;
}

export function fmtDate(t: number | null | undefined, now: number = Date.now()): string {
  if (t == null) return "—";
  const d = new Date(t);
  const n = new Date(now);
  const hm = `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  if (d.toDateString() === n.toDateString()) return `Today ${hm}`;
  if (new Date(now - 864e5).toDateString() === d.toDateString()) return `Yesterday ${hm}`;
  return d.toLocaleDateString(
    "en",
    d.getFullYear() === n.getFullYear()
      ? { month: "short", day: "numeric" }
      : { month: "short", day: "numeric", year: "numeric" },
  );
}

export interface FolderGlyphProps {
  size?: number;
  on?: boolean;
}

export function FolderGlyph(rawProps: FolderGlyphProps): JSX.Element {
  const props = mergeProps({ size: 14 }, rawProps);
  const w = () => Math.round(props.size * 1.05);
  const h = () => Math.round(props.size * 0.78);
  const c = () => (props.on ? "var(--ink-on-accent-2)" : "oklch(0.68 0.06 230)");
  return (
    <span
      aria-hidden="true"
      style={sx({ position: "relative", width: `${w()}px`, height: `${props.size}px`, flex: "none", display: "inline-block" })}
    >
      <span
        style={sx({
          position: "absolute",
          left: 0,
          top: `${props.size - h() - Math.max(1, Math.round(props.size * 0.12))}px`,
          width: `${Math.round(w() * 0.45)}px`,
          height: `${Math.max(2, Math.round(props.size * 0.2))}px`,
          borderRadius: "1px 1px 0 0",
          background: c(),
          opacity: 0.8,
        })}
      />
      <span
        style={sx({
          position: "absolute",
          left: 0,
          bottom: 0,
          width: `${w()}px`,
          height: `${h()}px`,
          borderRadius: props.size >= 28 ? "3px" : "1.5px",
          background: props.on ? c() : "linear-gradient(180deg, oklch(0.72 0.06 230), oklch(0.56 0.06 230))",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), 0 1px 1px rgba(0,0,0,0.45)",
        })}
      />
    </span>
  );
}

export interface FileGlyphProps {
  size?: number;
  ext?: string;
  on?: boolean;
}

export function FileGlyph(rawProps: FileGlyphProps): JSX.Element {
  const props = mergeProps({ size: 14, ext: "" }, rawProps);
  const w = () => Math.round(props.size * 0.78);
  return (
    <span
      aria-hidden="true"
      style={sx({
        width: `${Math.round(props.size * 1.05)}px`,
        height: `${props.size}px`,
        flex: "none",
        display: "inline-flex",
        justifyContent: "center",
      })}
    >
      <span
        style={sx({
          width: `${w()}px`,
          height: `${props.size}px`,
          boxSizing: "border-box",
          borderRadius: props.size >= 28 ? "3px" : "1.5px",
          display: "flex",
          alignItems: "flex-end",
          justifyContent: "center",
          paddingBottom: `${Math.round(props.size * 0.14)}px`,
          background: "linear-gradient(180deg, rgba(255,255,255,0.16), rgba(255,255,255,0.05))",
          border: `1px solid ${props.on ? "rgba(4,20,24,0.45)" : "rgba(255,255,255,0.22)"}`,
          boxShadow: "0 1px 1px rgba(0,0,0,0.45)",
        })}
      >
        <Show when={props.size >= 28 && props.ext}>
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: `${Math.max(8, Math.round(props.size * 0.17))}px`,
              fontWeight: 600,
              letterSpacing: "0.04em",
              textTransform: "uppercase",
              color: props.on ? "var(--ink-on-accent)" : "var(--ink-glyph)",
            })}
          >
            {props.ext}
          </span>
        </Show>
      </span>
    </span>
  );
}

export interface EntryIconProps {
  e: FileEntry;
  size?: number;
  on?: boolean;
}

export function EntryIcon(rawProps: EntryIconProps): JSX.Element {
  const props = mergeProps({ size: 14 }, rawProps);
  return (
    <Show
      when={props.e.thumb}
      fallback={
        <Show
          when={props.e.kind === "folder"}
          fallback={<FileGlyph size={props.size} ext={extOf(props.e.name)} on={props.on} />}
        >
          <FolderGlyph size={props.size} on={props.on} />
        </Show>
      }
    >
      {(t) => <Thumb size={props.size} src={t().src} fill={t().fill} color={t().color} selected={props.on} />}
    </Show>
  );
}

export const capStyle: SxStyle = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
  color: "var(--ink-caption)",
};
