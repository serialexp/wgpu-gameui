// Port of components/viewport/TransformReadout.jsx (Forge DS snapshot 1797569150-6948).
//
// Live readout beside the cursor while a transform drag is in flight, plus the viewport's other
// pointer-following overlays: the selection marquee, the measure line and the corner stats.
//
// These redraw every pointer move, so lists here (the readout's values, the stats rows) are
// rendered with `Index`: a new array of the same length patches each row's text in place
// instead of rebuilding the rows, as React's key-by-position does.

import { createMemo, Index, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { hudGlass } from "./HudBar.tsx";

const mono: SxStyle = { fontFamily: "var(--font-mono)" };
const AXC: Record<string, string> = { x: "var(--axis-x)", y: "var(--axis-y)", z: "var(--axis-z)" };
const MODE = {
  move: { glyph: "✥", label: "Move" },
  rotate: { glyph: "⟳", label: "Rotate" },
  scale: { glyph: "⤢", label: "Scale" },
};
const fmt = (n: number, p: number) => (n >= 0 ? "+" : "−") + Math.abs(n).toFixed(p);

export type TransformMode = "move" | "rotate" | "scale";

/** Live readout beside the cursor during a transform drag: mode, axis constraint, deltas (or typed value), snap, key hints. Absolutely positioned at x/y in the viewport. */
export interface TransformReadoutProps {
  mode?: TransformMode;
  /** "x" | "y" | "z" | "xy" | "xz" | "yz"; omit for free. */
  axis?: string;
  /** [dx, dy, dz], or a single value (rotate, uniform scale). */
  values?: number[];
  /** Default m / ° / ×. */
  unit?: string;
  precision?: number;
  /** Active snap step, e.g. "0.5 m". */
  snap?: string | null;
  /** Numeric entry in progress — replaces the values with a caret field. */
  typed?: string | null;
  x?: number;
  y?: number;
  hints?: boolean;
}

// axis: "x" | "y" | "z" | "xy" | "xz" | "yz" | null (free). values: [dx, dy, dz] (or one value for rotate / uniform scale). typed: numeric entry in progress.
export function TransformReadout(rawProps: TransformReadoutProps): JSX.Element {
  const props = mergeProps(
    { mode: "move" as TransformMode, values: [0, 0, 0] as number[], precision: 2, x: 0, y: 0, hints: true },
    rawProps,
  );
  const m = () => MODE[props.mode] || MODE.move;
  const u = () => props.unit ?? (props.mode === "rotate" ? "°" : props.mode === "scale" ? "×" : "m");
  const axes = createMemo(() => (props.axis ? props.axis.split("") : null));
  const shown = createMemo(() => {
    const v = props.values;
    const a = axes();
    if (v.length === 1) return [{ id: a ? a[0] : null, v: v[0] }];
    return ["x", "y", "z"].map((id, i) => ({ id, v: v[i] })).filter((e) => !a || a.includes(e.id));
  });
  return (
    <div
      style={sx(
        {
          position: "absolute",
          left: `${props.x + 16}px`,
          top: `${props.y + 14}px`,
          zIndex: "var(--z-overlay)",
          pointerEvents: "none",
          display: "flex",
          flexDirection: "column",
          gap: "3px",
          padding: "4px 7px 5px",
        },
        hudGlass,
        { whiteSpace: "nowrap" },
      )}
    >
      <div style={{ display: "flex", "align-items": "center", gap: "7px" }}>
        <span style={sx({ fontSize: "10.5px", color: "var(--ink-title)", textShadow: "var(--carve)" })}>
          <span style={{ color: "var(--accent-tick)", "margin-right": "4px" }}>{m().glyph}</span>
          {m().label}
        </span>
        <Show
          when={axes()}
          fallback={<span style={sx({ ...mono, fontSize: "8.5px", color: "var(--ink-caption)" })}>free</span>}
        >
          {(a) => (
            <span style={{ display: "flex", gap: "2px" }}>
              <Index each={a()}>
                {(id) => (
                  <span
                    style={sx({
                      ...mono,
                      fontSize: "8.5px",
                      fontWeight: 700,
                      padding: "0 3px",
                      borderRadius: "2px",
                      background: AXC[id()],
                      color: "#0a0d0f",
                    })}
                  >
                    {id().toUpperCase()}
                  </span>
                )}
              </Index>
            </span>
          )}
        </Show>
        <Show when={props.snap}>
          <span style={sx({ ...mono, fontSize: "8.5px", color: "var(--accent-tick)" })}>snap {props.snap}</span>
        </Show>
      </div>
      <div style={sx({ display: "flex", alignItems: "baseline", gap: "9px", ...mono, fontSize: "11px", color: "var(--ink-value)" })}>
        <Show
          when={props.typed == null}
          fallback={
            <span style={{ color: "var(--ink-max)" }}>
              {props.typed}
              <span
                style={sx({
                  display: "inline-block",
                  width: "1px",
                  height: "11px",
                  marginLeft: "1px",
                  verticalAlign: "-1px",
                  background: "var(--accent)",
                })}
              />
              <span style={{ color: "var(--ink-dim)", "margin-left": "3px" }}>{u()}</span>
            </span>
          }
        >
          <Index each={shown()}>
            {(e) => (
              <span style={{ display: "flex", "align-items": "baseline", gap: "3px" }}>
                <Show when={e().id}>
                  {(id) => <span style={{ "font-size": "8.5px", color: AXC[id()] }}>{id().toUpperCase()}</span>}
                </Show>
                {props.mode === "scale" ? e().v.toFixed(props.precision) : fmt(e().v, props.precision)}
                <span style={{ color: "var(--ink-dim)" }}>{u()}</span>
              </span>
            )}
          </Index>
        </Show>
      </div>
      <Show when={props.hints}>
        <div style={sx({ ...mono, fontSize: "8.5px", color: "var(--ink-caption)" })}>
          {props.typed != null ? "Enter apply · Esc cancel" : "X Y Z axis · ⇧ plane · type a value · Esc cancel"}
        </div>
      </Show>
    </div>
  );
}

/** Rubber-band selection box. add = ⇧, subtract = Ctrl (dashed). */
export interface SelectionMarqueeProps {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
  mode?: "replace" | "add" | "subtract";
  count?: number;
}

// Rubber-band selection box. mode: replace | add (⇧) | subtract (Ctrl). count: objects inside so far.
export function SelectionMarquee(rawProps: SelectionMarqueeProps): JSX.Element {
  const props = mergeProps({ mode: "replace" as const }, rawProps);
  const badge = () => (props.mode === "add" ? "+" : props.mode === "subtract" ? "−" : null);
  const right = () => props.x1 >= props.x0;
  const down = () => props.y1 >= props.y0;
  return (
    <div
      style={sx({
        position: "absolute",
        left: `${Math.min(props.x0, props.x1)}px`,
        top: `${Math.min(props.y0, props.y1)}px`,
        width: `${Math.abs(props.x1 - props.x0)}px`,
        height: `${Math.abs(props.y1 - props.y0)}px`,
        zIndex: "var(--z-overlay)",
        pointerEvents: "none",
        boxSizing: "border-box",
        border: `1px ${props.mode === "subtract" ? "dashed" : "solid"} var(--accent)`,
        background: props.mode === "subtract" ? "rgba(0,0,0,0.12)" : "var(--accent-ring)",
        boxShadow: "0 0 0 1px rgba(0,0,0,0.45)",
      })}
    >
      <Show when={badge() || props.count != null}>
        <span
          style={sx(
            {
              position: "absolute",
              left: right() ? "100%" : "auto",
              right: right() ? "auto" : "100%",
              top: down() ? "100%" : "auto",
              bottom: down() ? "auto" : "100%",
              margin: "3px",
              display: "flex",
              gap: "4px",
              alignItems: "center",
              padding: "0 5px",
              height: "14px",
            },
            hudGlass,
            mono,
            { fontSize: "9px", color: "var(--accent-tick)", whiteSpace: "nowrap" },
          )}
        >
          <Show when={badge()}>
            <span style={{ "font-weight": 700 }}>{badge()}</span>
          </Show>
          {props.count != null ? `${props.count} ${props.count === 1 ? "object" : "objects"}` : null}
        </span>
      </Show>
    </div>
  );
}

export interface ScreenPoint {
  x: number;
  y: number;
}

/** Dashed point-to-point measure with a distance pill at the midpoint. Snapped ends draw as amber diamonds. */
export interface MeasureLineProps {
  a: ScreenPoint;
  b: ScreenPoint;
  label?: string;
  snapped?: [boolean, boolean];
}

function MeasureEnd(props: { p: ScreenPoint; s: boolean }): JSX.Element {
  return (
    <span
      style={sx({
        position: "absolute",
        left: `${props.p.x - 4}px`,
        top: `${props.p.y - 4}px`,
        width: "8px",
        height: "8px",
        boxSizing: "border-box",
        border: "1.5px solid #f1f5f9",
        borderRadius: props.s ? "1px" : "50%",
        transform: props.s ? "rotate(45deg)" : "none",
        background: props.s ? "var(--warn-meta)" : "rgba(10,13,15,0.6)",
        boxShadow: "0 0 0 1px rgba(0,0,0,0.6)",
      })}
    />
  );
}

// Point-to-point measurement in screen space. label: the world distance, e.g. "4.25 m". Ends snap-marked when `snapped`.
export function MeasureLine(rawProps: MeasureLineProps): JSX.Element {
  const props = mergeProps({ snapped: [false, false] as [boolean, boolean] }, rawProps);
  const len = () => Math.hypot(props.b.x - props.a.x, props.b.y - props.a.y);
  const ang = () => (Math.atan2(props.b.y - props.a.y, props.b.x - props.a.x) * 180) / Math.PI;
  return (
    <div style={sx({ position: "absolute", inset: 0, zIndex: "var(--z-overlay)", pointerEvents: "none" })}>
      <span
        style={sx({
          position: "absolute",
          left: `${props.a.x}px`,
          top: `${props.a.y - 0.75}px`,
          width: `${len()}px`,
          height: "1.5px",
          transformOrigin: "0 50%",
          transform: `rotate(${ang()}deg)`,
          backgroundImage: "repeating-linear-gradient(90deg, #f1f5f9 0 6px, transparent 6px 9px)",
          filter: "drop-shadow(0 0 1px rgba(0,0,0,0.9))",
        })}
      />
      <MeasureEnd p={props.a} s={props.snapped[0]} />
      <MeasureEnd p={props.b} s={props.snapped[1]} />
      <Show when={props.label}>
        <span
          style={sx(
            {
              position: "absolute",
              left: `${(props.a.x + props.b.x) / 2}px`,
              top: `${(props.a.y + props.b.y) / 2}px`,
              transform: "translate(-50%, -50%)",
              padding: "1px 6px",
            },
            hudGlass,
            mono,
            { fontSize: "10px", color: "var(--ink-max)", whiteSpace: "nowrap" },
          )}
        >
          {props.label}
        </span>
      </Show>
    </div>
  );
}

export interface ViewportStatsRow {
  label: string;
  value: number | string;
  budget?: number;
  warn?: boolean;
}

/** Corner stats panel. Rows over budget (or flagged warn) turn amber. */
export interface ViewportStatsProps {
  title?: string;
  rows: ViewportStatsRow[];
}

// Corner stats. rows: [{ label, value, budget?, warn? }] — over budget (or warn) turns the row amber.
export function ViewportStats(rawProps: ViewportStatsProps): JSX.Element {
  const props = mergeProps({ rows: [] as ViewportStatsRow[] }, rawProps);
  return (
    <div
      style={sx(
        {
          display: "inline-grid",
          gridTemplateColumns: "auto auto",
          columnGap: "12px",
          rowGap: "1px",
          padding: "4px 8px 5px",
        },
        hudGlass,
        mono,
        { fontSize: "9.5px", pointerEvents: "none" },
      )}
    >
      <Show when={props.title}>
        <span
          style={sx({
            gridColumn: "1 / -1",
            fontSize: "8.5px",
            letterSpacing: "var(--track-caption)",
            textTransform: "uppercase",
            color: "var(--ink-glyph)",
            marginBottom: "2px",
          })}
        >
          {props.title}
        </span>
      </Show>
      <Index each={props.rows}>
        {(r) => {
          const hot = () => {
            const row = r();
            return !!row.warn || (row.budget != null && typeof row.value === "number" && row.value > row.budget);
          };
          return (
            <>
              <span style={{ color: hot() ? "var(--warn-meta)" : "var(--ink-caption)" }}>{r().label}</span>
              <span style={{ "text-align": "right", color: hot() ? "var(--warn-banner-ink)" : "var(--ink-value)" }}>
                {typeof r().value === "number" ? (r().value as number).toLocaleString("en-US") : r().value}
                <Show when={r().budget != null}>
                  <span style={{ color: hot() ? "var(--warn-meta)" : "var(--ink-disabled)" }}>
                    {` / ${(r().budget as number).toLocaleString("en-US")}`}
                  </span>
                </Show>
              </span>
            </>
          );
        }}
      </Index>
    </div>
  );
}
