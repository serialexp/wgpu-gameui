// Port of components/data/Thumb.jsx (Forge DS snapshot 1797569150-6948).
//
// Leading visual for a row: a tiny tile that sits where the glyph would. Resolution order:
// src (image) → fill (sample paint) → color (swatch) → name (monogram on a hashed-hue plate) → glyph → slot.
// Every tile gets the same hard 1px edge + top highlight as AssetGrid tiles, so mixed rows line up.

import { type JSX, Match, mergeProps, Switch } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";

/** The hue (0–359) a name hashes to; stable per item. */
export function hueOf(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
  return h % 360;
}

/** One or two initials for a monogram. */
export function initials(s: string): string {
  const w = s
    .replace(/[^a-zA-Z0-9]+/g, " ")
    .trim()
    .split(" ")
    .filter(Boolean);
  return (w.length > 1 ? w[0][0] + w[1][0] : (w[0] || "?").slice(0, 2)).toUpperCase();
}

/** Leading row visual (image / monogram / swatch / glyph / empty slot) that sits where a glyph would. */
export interface ThumbProps {
  /** Image URL — cover-cropped. Wins over everything else. */
  src?: string;
  /** Sample paint (CSS background) standing in for an image. */
  fill?: string;
  /** Solid swatch — materials, layers, tags. */
  color?: string;
  /** Monogram source: initials on a plate whose hue is hashed from the name (stable per item). */
  name?: string;
  glyph?: string;
  /** Force the hatched empty slot ("an image goes here"). Also the fallback when nothing else is given. */
  slot?: boolean;
  /** px. 14 in 22px rows, 26 in two-line rows. Default 14. */
  size?: number;
  /** "cover" crops photos edge-to-edge; "contain" sits a transparent icon on a raised plate. Default "cover". */
  fit?: "cover" | "contain";
  round?: boolean;
  /** Darkens the edge to sit on an accent row. */
  selected?: boolean;
  title?: string;
}

const LIT = "inset 0 1px 0 rgba(255,255,255,0.14), 0 1px 1px rgba(0,0,0,0.45)";
const PLATE = "linear-gradient(180deg, rgba(255,255,255,0.2), rgba(255,255,255,0.06) 55%, rgba(0,0,0,0.12)), #1d2328";

export function Thumb(rawProps: ThumbProps): JSX.Element {
  const props = mergeProps({ slot: false, size: 14, round: false, selected: false, fit: "cover" as const }, rawProps);
  const box = (): SxStyle => ({
    width: `${props.size}px`,
    height: `${props.size}px`,
    flex: "none",
    boxSizing: "border-box",
    borderRadius: props.round ? "50%" : props.size >= 24 ? "3px" : "2px",
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    overflow: "hidden",
    position: "relative",
  });
  const edge = () => (props.selected ? "1px solid rgba(4,20,24,0.55)" : "1px solid var(--edge-hard)");
  // The image never reaches the bevel: cover keeps a 1px lip, contain a margin that scales with size.
  const pad = () => (props.fit === "contain" ? Math.max(2, Math.round(props.size / 8)) : 1);
  const hue = () => hueOf(props.name ?? "");
  return (
    <Switch
      fallback={
        <span
          title={props.title || "No image"}
          style={sx({
            ...box(),
            border: `1px dashed ${props.selected ? "rgba(4,20,24,0.45)" : "rgba(255,255,255,0.16)"}`,
            background: "repeating-linear-gradient(135deg, rgba(255,255,255,0.05) 0 1px, transparent 1px 3px), var(--well-deep)",
          })}
        />
      }
    >
      <Match when={props.src || props.fill}>
        <span title={props.title} style={sx({ ...box(), border: edge(), boxShadow: "0 1px 1px rgba(0,0,0,0.5)", background: props.fill || PLATE })}>
          {props.src ? (
            <img
              src={props.src}
              alt=""
              draggable={false}
              style={sx({
                position: "absolute",
                inset: `${pad()}px`,
                width: `calc(100% - ${pad() * 2}px)`,
                height: `calc(100% - ${pad() * 2}px)`,
                objectFit: props.fit,
                display: "block",
                borderRadius: props.fit === "cover" ? "1px" : 0,
                filter: props.fit === "contain" ? "drop-shadow(0 1px 0.5px rgba(0,0,0,0.55))" : "none",
              })}
            />
          ) : null}
          {/* Raised in both fits: the highlight/shade is an overlay on top of the image, so the photo can't paint over it. */}
          <span
            aria-hidden="true"
            style={sx({
              position: "absolute",
              inset: 0,
              borderRadius: "inherit",
              pointerEvents: "none",
              boxShadow:
                "inset 0 1px 0 rgba(255,255,255,0.3), inset 1px 0 0 rgba(255,255,255,0.1), inset -1px 0 0 rgba(0,0,0,0.25), inset 0 -1px 0 rgba(0,0,0,0.45)",
            })}
          />
        </span>
      </Match>
      <Match when={props.color}>
        <span title={props.title} style={sx({ ...box(), border: edge(), boxShadow: LIT, background: props.color })} />
      </Match>
      <Match when={props.name && !props.slot}>
        <span
          title={props.title}
          style={sx({
            ...box(),
            border: edge(),
            boxShadow: LIT,
            background: `linear-gradient(180deg, oklch(0.46 0.06 ${hue()}), oklch(0.36 0.05 ${hue()}))`,
            fontFamily: "var(--font-mono)",
            fontSize: `${Math.max(6.5, Math.round(props.size * 0.46))}px`,
            fontWeight: 600,
            letterSpacing: "-0.02em",
            color: `oklch(0.93 0.04 ${hue()})`,
            textShadow: "0 1px 0 rgba(0,0,0,0.35)",
          })}
        >
          {props.size < 12 ? initials(props.name ?? "")[0] : initials(props.name ?? "")}
        </span>
      </Match>
      <Match when={props.glyph && !props.slot}>
        <span
          title={props.title}
          style={sx({
            ...box(),
            fontSize: `${Math.round(props.size * 0.72)}px`,
            color: props.selected ? "var(--ink-on-accent-2)" : "var(--ink-muted)",
          })}
        >
          {renderGlyph(props.glyph)}
        </span>
      </Match>
    </Switch>
  );
}
