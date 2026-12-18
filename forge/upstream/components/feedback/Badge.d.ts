import * as React from "react";

/** Sunken mono chip (a.k.a. chip, tag, pill, label, state chip, hue chip, well chip). Stamped into the surface; not clickable — for toggles use FilterChip, for counts use CountBubble. */
export interface BadgeProps {
  /** Fixed state vocabulary. Ignored when hue is set. */
  tone?: "draft" | "baked" | "stale" | "error" | "live";
  /** oklch hue angle (0–360) — identity chips: model, project, owner. Same depth as tones, tinted plate + ink. */
  hue?: number;
  /** Uppercase + tracked. Default true for tones, false for hue chips. */
  caps?: boolean;
  icon?: React.ReactNode;
  title?: string;
  children?: React.ReactNode;
}

export declare function Badge(props: BadgeProps): React.JSX.Element;
