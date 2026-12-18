// Port of components/feedback/Banner.jsx (Forge DS snapshot 1797569150-6948).
//
// Persistent inline message. Tone rule on the leading edge, glyph, tinted ink.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

export type BannerTone = "info" | "warn" | "error";

const T: Record<BannerTone, { bg: string; rule: string; glyph: string; gc: string; ink: string }> = {
  info: { bg: "rgba(0,0,0,0.35)", rule: "var(--accent)", glyph: "info", gc: "var(--accent-dirty)", ink: "var(--ink-row)" },
  warn: {
    bg: "var(--warn-banner-bg)",
    rule: "var(--warn-rule)",
    glyph: "warning",
    gc: "var(--warn-meta)",
    ink: "var(--warn-banner-ink)",
  },
  error: {
    bg: "var(--danger-banner-bg)",
    rule: "var(--danger-rule)",
    glyph: "x-circle",
    gc: "oklch(0.72 0.16 var(--hue-danger))",
    ink: "var(--danger-banner-ink)",
  },
};

/** Persistent inline message with leading tone rule. */
export interface BannerProps {
  tone?: BannerTone;
  children?: JSX.Element;
}

export function Banner(rawProps: BannerProps): JSX.Element {
  const props = mergeProps({ tone: "info" as BannerTone }, rawProps);
  const t = () => T[props.tone] || T.info;
  return (
    <div
      style={sx({
        display: "flex",
        gap: "9px",
        padding: "9px 10px",
        borderRadius: "var(--radius)",
        background: t().bg,
        border: "1px solid var(--rule)",
        borderLeft: `2px solid ${t().rule}`,
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05)",
      })}
    >
      <span style={sx({ display: "flex", paddingTop: "1px", color: t().gc })}>
        {renderGlyph(t().glyph, "var(--icon-key)")}
      </span>
      <span style={sx({ fontSize: "var(--text-menu)", lineHeight: 1.5, color: t().ink, textWrap: "pretty" })}>
        {props.children}
      </span>
    </div>
  );
}
