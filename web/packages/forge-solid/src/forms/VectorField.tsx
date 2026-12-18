// Port of components/forms/VectorField.jsx (Forge DS snapshot 1797569150-6948).
//
// 2- or 3-axis numeric field. Drag an axis tag to scrub. Tints encode direction, not letter.

import { createSignal, Index, type JSX, mergeProps, onCleanup, onMount, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useDrag } from "./useDrag.ts";

const TINT = ["var(--axis-x)", "var(--axis-y)", "var(--axis-z)"];

/** 2/3-axis numeric field with scrubbable tinted axis tags. */
export interface VectorFieldProps {
  label?: string;
  value: number[];
  axes?: string[];
  step?: number;
  precision?: number;
  onChange?: (v: number[]) => void;
  labelWidth?: number;
}

export function VectorField(rawProps: VectorFieldProps): JSX.Element {
  const props = mergeProps({ value: [0, 0, 0], step: 0.05, precision: 2, labelWidth: 62 }, rawProps);
  const tags = () => props.axes || (props.value.length === 2 ? ["X", "Y"] : ["X", "Y", "Z"]);
  const [active, setActive] = createSignal<number | null>(null);
  let origin: { i: number; x: number; base: number } | null = null;
  const [, start] = useDrag((e) => {
    const o = origin;
    if (!o) return;
    const next = props.value.slice();
    next[o.i] = +(o.base + (e.clientX - o.x) * props.step).toFixed(4);
    props.onChange?.(next);
  });
  onMount(() => {
    const up = () => setActive(null);
    window.addEventListener("mouseup", up);
    onCleanup(() => window.removeEventListener("mouseup", up));
  });
  return (
    <div
      style={sx({
        display: "grid",
        gridTemplateColumns: `${props.label ? `${props.labelWidth}px ` : ""}minmax(0, 1fr)`,
        alignItems: "center",
        gap: "9px",
      })}
    >
      <Show when={props.label}>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "9px",
            letterSpacing: "0.12em",
            textTransform: "uppercase",
            color: "var(--ink-label)",
          })}
        >
          {props.label}
        </span>
      </Show>
      <div
        style={sx({
          display: "grid",
          gridTemplateColumns: `repeat(${props.value.length}, minmax(0, 1fr))`,
          gap: "5px",
        })}
      >
        <Index each={props.value}>
          {(v, i) => {
            const on = () => active() === i;
            return (
              <div
                style={sx({
                  display: "flex",
                  alignItems: "stretch",
                  borderRadius: "var(--radius)",
                  overflow: "hidden",
                  background: "var(--well)",
                  border: `1px solid ${on() ? "var(--accent)" : "var(--well-border)"}`,
                  boxShadow: on() ? "var(--well-focus-ring)" : "var(--well-inset)",
                })}
              >
                <span
                  onMouseDown={(e) => {
                    e.preventDefault();
                    origin = { i, x: e.clientX, base: v() };
                    setActive(i);
                    start(e);
                  }}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "center",
                    width: "15px",
                    fontFamily: "var(--font-mono)",
                    fontSize: "9px",
                    fontWeight: 600,
                    cursor: "ew-resize",
                    userSelect: "none",
                    color: "var(--ink-max)",
                    borderRight: "1px solid rgba(0,0,0,0.55)",
                    background: on()
                      ? TINT[i]
                      : `linear-gradient(180deg, ${TINT[i]}, color-mix(in oklch, ${TINT[i]} 72%, black))`,
                    boxShadow: on() ? "inset 0 2px 3px rgba(0,0,0,0.4)" : "inset 0 1px 0 rgba(255,255,255,0.25)",
                  })}
                >
                  {tags()[i]}
                </span>
                <span
                  style={sx({
                    flex: 1,
                    minWidth: 0,
                    padding: "4px 6px",
                    textAlign: "right",
                    fontFamily: "var(--font-mono)",
                    fontSize: "11px",
                    color: "var(--ink-value)",
                  })}
                >
                  {Number(v()).toFixed(props.precision)}
                </span>
              </div>
            );
          }}
        </Index>
      </div>
    </div>
  );
}
