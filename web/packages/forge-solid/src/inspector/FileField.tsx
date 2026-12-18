// Port of components/inspector/FileField.jsx (Forge DS snapshot 1797569150-6948).
//
// A well, not a button — the linked file is a value. … browse (always), × clear (only when linked).
// Clicking the empty well also browses. Meta line indented to the value column.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/** Asset/file value well with browse and clear keys plus a meta line. */
export interface FileFieldProps {
  label?: string;
  file?: { name: string; meta: string } | null;
  mixed?: boolean;
  mixedCount?: number;
  accept?: string;
  onBrowse?: () => void;
  onClear?: () => void;
  labelWidth?: number;
}

export function FileField(rawProps: FileFieldProps): JSX.Element {
  const props = mergeProps({ label: "File", mixed: false, accept: "png · ktx2 · exr", labelWidth: 52 }, rawProps);
  const linked = () => !!props.file && !props.mixed;
  const name = () => (props.mixed ? "Mixed" : linked() ? props.file?.name : "No file — click to browse");
  const meta = () =>
    props.mixed
      ? props.mixedCount
        ? `${props.mixedCount} different files`
        : "multiple values"
      : linked()
        ? props.file?.meta
        : props.accept;
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "3px" })}>
      <div
        style={sx({
          display: "grid",
          gridTemplateColumns: `${props.labelWidth}px minmax(0, 1fr)`,
          alignItems: "center",
          gap: "7px",
        })}
      >
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "var(--track-prop)",
            textTransform: "uppercase",
            color: "var(--ink-label)",
          })}
        >
          {props.label}
        </span>
        <span
          onClick={() => !linked() && !props.mixed && props.onBrowse?.()}
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "6px",
            height: "23px",
            padding: "0 2px 0 6px",
            boxSizing: "border-box",
            borderRadius: "var(--radius)",
            background: "var(--well)",
            border: "1px solid var(--well-border)",
            boxShadow: "var(--well-inset-row)",
            cursor: linked() || props.mixed ? "default" : "pointer",
            minWidth: 0,
          })}
        >
          <span style={sx({ fontSize: "11px", color: linked() ? "var(--accent-glyph)" : "var(--ink-disabled-glyph)" })}>
            ◧
          </span>
          <span
            style={sx({
              flex: 1,
              minWidth: 0,
              fontFamily: linked() ? "var(--font-mono)" : "var(--font-sans)",
              fontSize: "var(--text-dense)",
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
              color: linked() ? "var(--ink-value)" : props.mixed ? "var(--ink-disabled)" : "var(--ink-caption)",
            })}
          >
            {name()}
          </span>
          <span onClick={(e) => e.stopPropagation()} style={sx({ display: "flex", gap: "1px" })}>
            {linked() ? (
              <Key tone="ghost" size={17} pad="0" travel={1} onClick={() => props.onClear?.()} title="Clear">
                ×
              </Key>
            ) : null}
            <Key tone="ghost" size={17} pad="0" travel={1} onClick={props.onBrowse && (() => props.onBrowse?.())} title="Browse">
              …
            </Key>
          </span>
        </span>
      </div>
      <span
        style={sx({
          paddingLeft: `${props.labelWidth + 7}px`,
          fontFamily: "var(--font-mono)",
          fontSize: "9px",
          color: linked() ? "var(--ink-dim)" : "var(--ink-disabled)",
          whiteSpace: "nowrap",
          overflow: "hidden",
          textOverflow: "ellipsis",
        })}
      >
        {meta()}
      </span>
    </div>
  );
}
