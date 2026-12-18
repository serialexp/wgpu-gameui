// Port of components/feedback/Badge.jsx (Forge DS snapshot 1797569150-6948).
//
// Sunken mono chip — stamped into the surface. Identical size in every context.
// tone = fixed state vocabulary; hue = any oklch hue angle for identity chips (model, project, owner).

import { children, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

export type BadgeTone = "draft" | "baked" | "stale" | "error" | "live";

interface ToneLook {
  bg: string;
  ink: string;
  border?: string;
  sh?: string;
  ts?: string;
}

const TONES: Record<BadgeTone, ToneLook> = {
  draft: {
    bg: "linear-gradient(180deg, rgba(0,0,0,0.45), rgba(255,255,255,0.05))",
    ink: "var(--ink-chip)",
    border: "rgba(0,0,0,0.6)",
    sh: "var(--chip-inset-neutral)",
    ts: "var(--carve-deep)",
  },
  baked: { bg: "linear-gradient(180deg, var(--ok-chip-top), var(--ok-chip-bottom))", ink: "var(--ok-chip-ink)" },
  stale: { bg: "linear-gradient(180deg, var(--warn-chip-top), var(--warn-chip-bottom))", ink: "var(--warn-chip-ink)" },
  error: {
    bg: "linear-gradient(180deg, var(--danger-chip-top), var(--danger-chip-bottom))",
    ink: "var(--danger-chip-ink)",
    border: "rgba(0,0,0,0.7)",
    sh: "inset 0 1px 3px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.07)",
  },
  live: { bg: "linear-gradient(180deg, var(--live-top), var(--live-bottom))", ink: "var(--live-ink)" },
};

/** Sunken mono chip (a.k.a. chip, tag, pill, label, state chip, hue chip, well chip). Stamped into the surface; not clickable — for toggles use FilterChip, for counts use CountBubble. */
export interface BadgeProps {
  /** Fixed state vocabulary. Ignored when hue is set. */
  tone?: BadgeTone;
  /** oklch hue angle (0–360) — identity chips: model, project, owner. Same depth as tones, tinted plate + ink. */
  hue?: number;
  /** Uppercase + tracked. Default true for tones, false for hue chips. */
  caps?: boolean;
  icon?: JSX.Element;
  title?: string;
  children?: JSX.Element;
}

export function Badge(rawProps: BadgeProps): JSX.Element {
  const props = mergeProps({ tone: "draft" as BadgeTone }, rawProps);
  const icon = children(() => props.icon);
  const t = (): ToneLook =>
    props.hue != null
      ? {
          bg: `linear-gradient(180deg, oklch(0.36 0.06 ${props.hue}), oklch(0.44 0.08 ${props.hue}))`,
          ink: `oklch(0.9 0.08 ${props.hue})`,
        }
      : TONES[props.tone] || TONES.draft;
  const upper = () => (props.caps != null ? props.caps : props.hue == null);
  return (
    <span
      title={props.title}
      style={sx({
        display: "inline-flex",
        alignItems: "center",
        gap: "5px",
        padding: "1px 7px 2px",
        borderRadius: "var(--radius)",
        fontFamily: "var(--font-mono)",
        fontSize: upper() ? "9px" : "9.5px",
        letterSpacing: upper() ? "var(--track-badge)" : 0,
        textTransform: upper() ? "uppercase" : "none",
        whiteSpace: "nowrap",
        background: t().bg,
        border: `1px solid ${t().border || "var(--edge-hard)"}`,
        boxShadow: t().sh || "var(--chip-inset)",
        color: t().ink,
        textShadow: t().ts || "0 -1px 0 rgba(0,0,0,0.6)",
      })}
    >
      {icon() ? <span style={{ "font-size": "8px" }}>{icon()}</span> : null}
      {props.children}
    </span>
  );
}
