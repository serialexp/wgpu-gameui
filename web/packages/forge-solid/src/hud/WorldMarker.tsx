// Port of components/hud/WorldMarker.jsx (Forge DS snapshot 1797569150-6948).
//
// A badge pinned to a world point projected to screen (x, y within the positioned parent).
// On screen: badge sits above the point on a 1px stem with a dot at the anchor. Off screen: clamps to the
// `bounds` edge inset by `margin` and grows an arrow pointing at where the point really is. Hover shows `label`.
//
// The placement is one memo of the props; a marker tracking a moving point patches the left/top of
// its few nodes per frame and builds nothing.

import { createMemo, createSignal, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";

export type WorldMarkerTone = "warn" | "danger" | "ok" | "info";

const TONES: Record<WorldMarkerTone, { bg: string; ink: string; edge: string }> = {
  warn: {
    bg: "linear-gradient(180deg, var(--warn-chip-bottom), var(--warn-chip-top))",
    ink: "var(--warn-chip-ink)",
    edge: "var(--warn-rule)",
  },
  danger: {
    bg: "linear-gradient(180deg, var(--danger-chip-bottom), var(--danger-chip-top))",
    ink: "var(--danger-chip-ink)",
    edge: "var(--danger-rule)",
  },
  ok: { bg: "linear-gradient(180deg, var(--ok-chip-bottom), var(--ok-chip-top))", ink: "var(--ok-chip-ink)", edge: "var(--ok)" },
  info: { bg: "rgba(16,20,24,0.86)", ink: "var(--ink-emph)", edge: "rgba(255,255,255,0.2)" },
};

/** Badge pinned to a projected world point. On screen: badge on a stem above the point. Off screen: clamps to the bounds edge with an arrow toward the point. Hover shows label + detail. Place inside a positioned viewport. */
export interface WorldMarkerProps {
  /** Screen position of the world point, px within the parent. */
  x: number;
  y: number;
  /** Viewport size for edge clamping. Omit to never clamp. */
  bounds?: { width: number; height: number };
  /** Edge inset when clamped. Default 16. */
  margin?: number;
  /** Phosphor name, drawn fill. Default "warning". */
  icon?: string;
  tone?: WorldMarkerTone;
  label?: string;
  detail?: string;
  /** E.g. pan the camera to the point. */
  onClick?: () => void;
  /** Badge px. Default 20. */
  size?: number;
}

export interface MarkerPlacement {
  /** The point is outside the inset bounds: the badge is clamped and shows an arrow. */
  off: boolean;
  /** Clamped anchor. */
  cx: number;
  cy: number;
  /** Arrow direction, radians, from the anchor toward the real point. */
  ang: number;
  /** Badge top-left. */
  bx: number;
  by: number;
}

/** Where a marker's badge goes for a point (x, y) in a viewport of `bounds` (unbounded when omitted). */
export function placeMarker(
  x: number,
  y: number,
  bounds: { width: number; height: number } | undefined,
  margin: number,
  size: number,
): MarkerPlacement {
  const W = bounds ? bounds.width : Number.POSITIVE_INFINITY;
  const H = bounds ? bounds.height : Number.POSITIVE_INFINITY;
  const off = x < margin || y < margin + size || x > W - margin || y > H - margin;
  const cx = off ? Math.max(margin, Math.min(W - margin, x)) : x;
  const cy = off ? Math.max(margin, Math.min(H - margin, y)) : y;
  const ang = off ? Math.atan2(y - cy, x - cx) : 0;
  return { off, cx, cy, ang, bx: cx - size / 2, by: off ? cy - size / 2 : cy - size - 8 };
}

export function WorldMarker(rawProps: WorldMarkerProps): JSX.Element {
  const props = mergeProps(
    { margin: 16, icon: "warning", tone: "warn" as WorldMarkerTone, size: 20 },
    rawProps,
  );
  const [hot, setHot] = createSignal(false);
  const t = () => TONES[props.tone] || TONES.warn;
  const pl = createMemo(() => placeMarker(props.x, props.y, props.bounds, props.margin, props.size));
  const W = () => (props.bounds ? props.bounds.width : Number.POSITIVE_INFINITY);
  const tipLeft = () => pl().cx < W() / 2;
  const click = () => props.onClick?.();
  return (
    <div
      style={sx({
        position: "absolute",
        left: 0,
        top: 0,
        width: 0,
        height: 0,
        zIndex: hot() ? "var(--z-tooltip)" : "var(--z-overlay)",
        pointerEvents: "none",
      })}
    >
      <Show
        when={!pl().off}
        fallback={
          <span
            data-marker-arrow=""
            style={sx({
              position: "absolute",
              left: `${pl().cx}px`,
              top: `${pl().cy}px`,
              width: 0,
              height: 0,
              transform: `rotate(${pl().ang}rad)`,
            })}
          >
            <span
              style={sx({
                position: "absolute",
                left: `${props.size / 2 + 1}px`,
                top: "-5px",
                width: 0,
                height: 0,
                borderTop: "5px solid transparent",
                borderBottom: "5px solid transparent",
                borderLeft: `7px solid ${t().edge}`,
                filter: "drop-shadow(0 0 1px #000)",
              })}
            />
          </span>
        }
      >
        <span
          data-marker-stem=""
          style={sx({
            position: "absolute",
            left: `${props.x - 0.5}px`,
            top: `${props.y - 8}px`,
            width: "1px",
            height: "8px",
            background: t().edge,
            boxShadow: "0 0 2px #000",
          })}
        />
        <span
          style={sx({
            position: "absolute",
            left: `${props.x - 2}px`,
            top: `${props.y - 2}px`,
            width: "4px",
            height: "4px",
            borderRadius: "50%",
            background: t().edge,
            boxShadow: "0 0 0 1px rgba(0,0,0,0.7)",
          })}
        />
      </Show>
      <button
        type="button"
        onClick={click}
        onMouseEnter={() => setHot(true)}
        onMouseLeave={() => setHot(false)}
        aria-label={props.label}
        style={sx({
          position: "absolute",
          left: `${pl().bx}px`,
          top: `${pl().by}px`,
          width: `${props.size}px`,
          height: `${props.size}px`,
          padding: 0,
          pointerEvents: "auto",
          cursor: props.onClick ? "pointer" : "default",
          borderRadius: "var(--radius-panel)",
          border: "1px solid rgba(0,0,0,0.7)",
          background: t().bg,
          color: t().ink,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          boxShadow: `${hot() ? `0 0 0 1px ${t().edge}, ` : ""}inset 0 1px 0 rgba(255,255,255,0.18), 0 2px 6px rgba(0,0,0,0.5)`,
        })}
      >
        <Icon name={props.icon} weight="fill" size={Math.round(props.size * 0.62)} />
      </button>
      <Show when={hot() && props.label}>
        <div
          style={sx(
            {
              position: "absolute",
              top: `${pl().by - 2}px`,
              transform: "translateY(-100%)",
              minWidth: "120px",
              maxWidth: "240px",
              padding: "6px 8px",
              borderRadius: "var(--radius)",
              background: "var(--surface-tooltip)",
              backdropFilter: "var(--blur-tooltip)",
              border: "1px solid rgba(0,0,0,0.7)",
              boxShadow: "var(--shadow-tooltip)",
              display: "flex",
              flexDirection: "column",
              gap: "2px",
            },
            tipLeft() ? { left: `${pl().bx + props.size + 8}px` } : { right: `${-pl().bx + 8}px` },
          )}
        >
          <span style={sx({ fontSize: "11px", color: "var(--ink-max)", fontWeight: 500 })}>{props.label}</span>
          <Show when={props.detail}>
            <span style={sx({ fontSize: "11px", color: "var(--ink-2)" })}>{props.detail}</span>
          </Show>
          <Show when={pl().off}>
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-caption)",
                letterSpacing: "var(--track-caption)",
                textTransform: "uppercase",
                color: "var(--ink-caption)",
              })}
            >
              Off screen{props.onClick ? " · click to go" : ""}
            </span>
          </Show>
        </div>
      </Show>
    </div>
  );
}
