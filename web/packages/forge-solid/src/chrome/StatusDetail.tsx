// Port of components/chrome/StatusDetail.jsx (Forge DS snapshot 1797569150-6948).
//
// Body for a StatusBar drop-up. Stacked sections, each optional, in this order:
// title · stack (segmented usage bar + legend) · rows (label/value, optional meter) · spark (bar history vs budget) · footer.
// The spark's bars share the sheet's width (1px minimum), so its length is bounded by the sheet, not by data.

import { createMemo, For, Index, type JSX, mergeProps } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

const hueInk = (h: number) => `oklch(0.72 0.11 ${h})`;
const well: SxStyle = {
  position: "relative",
  overflow: "hidden",
  borderRadius: "var(--radius)",
  background: "rgba(0,0,0,0.45)",
  boxShadow: "inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.06)",
};
const TONE: Record<string, string> = { ok: "var(--ok)", warn: "var(--warn-rule)", error: "var(--danger-rule)" };
const Rule = () => <div style={sx({ height: "1px", margin: "0 -10px", background: "#0a0c0d", boxShadow: "0 1px 0 #262b2f" })} />;

export interface StatusStackPart {
  label: string;
  value: number;
  display?: string;
  hue?: number;
}

export interface StatusDetailRow {
  label: JSX.Element;
  value: JSX.Element;
  meter?: number;
  tone?: "ok" | "warn" | "error";
  dim?: boolean;
  selectable?: boolean;
}

/** Drop-up body for a StatusBar zone (memory breakdown, disk partitions, frame times, connection info). All sections optional. */
export interface StatusDetailProps {
  /** Mono caps caption. */
  title?: string;
  /** Right side of the caption line, e.g. "5.1 / 16 GB". */
  meta?: JSX.Element;
  /** Segmented usage bar + legend. `hue` is an oklch hue angle. */
  stack?: StatusStackPart[];
  /** Denominator for `stack` (defaults to sum — pass capacity to show free space). */
  total?: number;
  /** Label/value rows; `meter` 0–1 draws a thin sunken gauge under the row. */
  rows?: StatusDetailRow[];
  /** Bar history (e.g. frame times); bars over `budget` turn warn. */
  spark?: number[];
  budget?: number;
  sparkUnit?: string;
  /** Actions row, e.g. Keys. */
  footer?: JSX.Element;
  /** px. Default 240. */
  width?: number;
}

type Section = "t" | "s" | "r" | "g" | "f";

export function StatusDetail(rawProps: StatusDetailProps): JSX.Element {
  const props = mergeProps({ rows: [] as StatusDetailRow[], sparkUnit: "", width: 240 }, rawProps);
  const sum = createMemo(() => (props.stack ? props.total || props.stack.reduce((a, s) => a + s.value, 0) : 0));
  const peak = createMemo(() => {
    const sp = props.spark;
    if (!sp) return 1;
    let m = props.budget || 0;
    for (const v of sp) if (v > m) m = v;
    return m * 1.1;
  });
  const sections = createMemo(() => {
    const out: Section[] = [];
    if (props.title) out.push("t");
    if (props.stack) out.push("s");
    if (props.rows.length) out.push("r");
    if (props.spark) out.push("g");
    if (props.footer) out.push("f");
    return out;
  });
  const over = (v: number) => !!props.budget && v > props.budget;
  const section = (k: Section): JSX.Element => {
    if (k === "t")
      return (
        <div
          style={sx({
            display: "flex",
            alignItems: "baseline",
            gap: "8px",
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "var(--track-caption)",
            textTransform: "uppercase",
            color: "var(--ink-caption)",
          })}
        >
          <span style={{ flex: "1" }}>{props.title}</span>
          {props.meta ? (
            <span style={sx({ color: "var(--ink-2)", letterSpacing: 0, textTransform: "none", fontSize: "10px" })}>
              {props.meta}
            </span>
          ) : null}
        </div>
      );
    if (k === "s")
      return (
        <div style={sx({ display: "flex", flexDirection: "column", gap: "6px" })}>
          <div style={sx({ ...well, display: "flex", height: "8px" })}>
            <For each={props.stack}>
              {(s) => (
                <span
                  title={s.label}
                  style={sx({
                    width: `${(s.value / sum()) * 100}%`,
                    background: hueInk(s.hue ?? 230),
                    boxShadow: "inset -1px 0 0 rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.2)",
                  })}
                />
              )}
            </For>
          </div>
          <For each={props.stack}>
            {(s) => (
              <div style={sx({ display: "flex", alignItems: "center", gap: "7px" })}>
                <span
                  style={sx({
                    width: "7px",
                    height: "7px",
                    borderRadius: "1px",
                    background: hueInk(s.hue ?? 230),
                    boxShadow: "inset 0 0 0 1px rgba(0,0,0,0.4)",
                  })}
                />
                <span style={sx({ flex: 1, color: "var(--ink-row)" })}>{s.label}</span>
                <span style={sx({ color: "var(--ink-value)", fontVariantNumeric: "tabular-nums" })}>
                  {s.display ?? s.value}
                </span>
              </div>
            )}
          </For>
        </div>
      );
    if (k === "r")
      return (
        <div style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>
          <For each={props.rows}>
            {(r) => (
              <div style={sx({ display: "flex", flexDirection: "column", gap: "3px" })}>
                <div style={sx({ display: "flex", alignItems: "baseline", gap: "10px" })}>
                  <span
                    style={sx({
                      flex: 1,
                      color: r.dim ? "var(--ink-muted)" : "var(--ink-row)",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                      whiteSpace: "nowrap",
                    })}
                  >
                    {r.label}
                  </span>
                  <span
                    style={sx({
                      color: (r.tone && TONE[r.tone]) || "var(--ink-value)",
                      fontVariantNumeric: "tabular-nums",
                      whiteSpace: "nowrap",
                      userSelect: r.selectable ? "text" : "none",
                    })}
                  >
                    {r.value}
                  </span>
                </div>
                {r.meter != null ? (
                  <div style={sx({ ...well, height: "4px" })}>
                    <span
                      style={sx({
                        position: "absolute",
                        inset: "0 auto 0 0",
                        width: `${Math.min(1, r.meter) * 100}%`,
                        background: (r.tone && TONE[r.tone]) || "var(--accent)",
                        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)",
                      })}
                    />
                  </div>
                ) : null}
              </div>
            )}
          </For>
        </div>
      );
    if (k === "g")
      return (
        <div style={sx({ display: "flex", flexDirection: "column", gap: "3px" })}>
          <div style={sx({ ...well, height: "40px", display: "flex", alignItems: "flex-end", gap: "1px", padding: "0 2px" })}>
            <Index each={props.spark}>
              {(v) => (
                <span
                  style={sx({
                    flex: 1,
                    minWidth: "1px",
                    height: `${(v() / peak()) * 100}%`,
                    background: over(v()) ? "var(--warn-rule)" : "var(--accent)",
                    opacity: over(v()) ? 1 : 0.8,
                  })}
                />
              )}
            </Index>
            {props.budget ? (
              <span
                style={sx({
                  position: "absolute",
                  left: 0,
                  right: 0,
                  bottom: `${(props.budget / peak()) * 100}%`,
                  height: "1px",
                  background: "repeating-linear-gradient(90deg, rgba(255,255,255,0.45) 0 3px, transparent 3px 6px)",
                })}
              />
            ) : null}
          </div>
          <div style={sx({ display: "flex", justifyContent: "space-between", fontSize: "9px", color: "var(--ink-dim)" })}>
            <span>{props.spark?.length} frames</span>
            {props.budget ? (
              <span>
                ┄ budget {props.budget}
                {props.sparkUnit}
              </span>
            ) : null}
          </div>
        </div>
      );
    return <div style={sx({ display: "flex", alignItems: "center", gap: "6px" })}>{props.footer}</div>;
  };
  return (
    <div
      style={sx({
        width: `${props.width}px`,
        padding: "9px 10px",
        boxSizing: "border-box",
        display: "flex",
        flexDirection: "column",
        gap: "9px",
        fontFamily: "var(--font-mono)",
        fontSize: "10px",
        lineHeight: "13px",
      })}
    >
      <For each={sections()}>
        {(k, i) => (
          <>
            {i() > 1 || (i() === 1 && !props.title) ? <Rule /> : null}
            {section(k)}
          </>
        )}
      </For>
    </div>
  );
}
