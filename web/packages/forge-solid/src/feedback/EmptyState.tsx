// Port of components/feedback/EmptyState.jsx (Forge DS snapshot 1797569150-6948).
import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

/** Centered empty message in a well with optional accent action. */
export interface EmptyStateProps {
  glyph?: string;
  title?: string;
  hint?: string;
  action?: string;
  onAction?: () => void;
  height?: number;
}

export function EmptyState(rawProps: EmptyStateProps): JSX.Element {
  const props = mergeProps({ glyph: "tray", height: 142 }, rawProps);
  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        gap: "9px",
        height: `${props.height}px`,
        padding: "14px",
        boxSizing: "border-box",
        borderRadius: "var(--radius)",
        background: "var(--well-deep)",
        border: "1px solid var(--edge-hard)",
        boxShadow: "inset 0 2px 5px rgba(0,0,0,0.6)",
      })}
    >
      <span style={sx({ fontSize: "20px", color: "var(--ink-empty)" })}>{renderGlyph(props.glyph, "24px")}</span>
      {props.title ? (
        <span style={sx({ fontSize: "var(--text-menu)", color: "var(--ink-tab)" })}>{props.title}</span>
      ) : null}
      {props.hint ? (
        <span
          style={sx({
            fontSize: "var(--text-dense)",
            textAlign: "center",
            lineHeight: 1.5,
            color: "var(--ink-caption)",
            textWrap: "pretty",
          })}
        >
          {props.hint}
        </span>
      ) : null}
      {props.action ? (
        <Key tone="accent" pad="5px 9px" onClick={props.onAction && (() => props.onAction?.())}>
          {props.action}
        </Key>
      ) : null}
    </div>
  );
}
