// Port of components/feedback/StatusIcon.jsx (Forge DS snapshot 1797569150-6948).
//
// Round raised badge carrying a tone glyph. Same edge + top highlight as Thumb/AssetGrid tiles.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

export type StatusTone = "info" | "ok" | "warn" | "error";

const TONES: Record<StatusTone, { glyph: string; ink: string; label: string }> = {
  info: { glyph: "info:bold", ink: "var(--accent-glyph)", label: "Info" },
  ok: { glyph: "check:bold", ink: "var(--ok)", label: "Success" },
  warn: { glyph: "exclamation-mark:bold", ink: "var(--warn-meta)", label: "Warning" },
  error: { glyph: "x:bold", ink: "var(--danger-text)", label: "Error" },
};

/** Round raised tone badge (info / ok / warn / error). Used by Modal and the dialogs; reusable in banners, rows, empty states. */
export interface StatusIconProps {
  tone?: StatusTone;
  /** px. 22 in dialogs, 14 inline in rows. Default 22. */
  size?: number;
  /** Override the tone's glyph; the tone still sets the colour. */
  glyph?: string;
  /** Tooltip + accessible label. Defaults to the tone name. */
  title?: string;
}

export function StatusIcon(rawProps: StatusIconProps): JSX.Element {
  const props = mergeProps({ tone: "info" as StatusTone, size: 22 }, rawProps);
  const t = () => TONES[props.tone] || TONES.info;
  const glyphSize = () => `${Math.round(props.size * 0.55)}px`;
  return (
    <span
      role="img"
      aria-label={props.title || t().label}
      title={props.title}
      style={sx({
        flex: "none",
        width: `${props.size}px`,
        height: `${props.size}px`,
        boxSizing: "border-box",
        borderRadius: "50%",
        display: "inline-flex",
        alignItems: "center",
        justifyContent: "center",
        fontSize: glyphSize(),
        fontWeight: 700,
        lineHeight: 1,
        color: t().ink,
        background: "linear-gradient(180deg, rgba(255,255,255,0.1), rgba(255,255,255,0.02))",
        border: "1px solid var(--edge-hard)",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.14), 0 1px 1px rgba(0,0,0,0.5)",
      })}
    >
      {renderGlyph(props.glyph || t().glyph, glyphSize())}
    </span>
  );
}
