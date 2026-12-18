// Port of components/inspector/PropertyRow.jsx (Forge DS snapshot 1797569150-6948).
//
// Label left / value right on a 52px column. The label IS the scrub handle (ew-resize).
// mixed → em dash, inert. Pass children instead of value for a custom control on the row.

import { children, createEffect, createSignal, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/** 21px label-left / value-right property row; label scrubs. */
export interface PropertyRowProps {
  label: string;
  value?: number;
  step?: number;
  precision?: number;
  unit?: string;
  mixed?: boolean;
  onChange?: (v: number) => void;
  labelWidth?: number;
  children?: JSX.Element;
}

export function PropertyRow(rawProps: PropertyRowProps): JSX.Element {
  const props = mergeProps({ step: 0.1, precision: 2, mixed: false, labelWidth: 52 }, rawProps);
  const [scrub, setScrub] = createSignal<{ x: number; base: number } | null>(null);
  // Upstream tests `children == null`; a row is numeric unless a control is passed.
  const control = children(() => props.children);
  const numeric = () => control() == null;
  const scrubs = () => numeric() && !props.mixed && !!props.onChange;
  createEffect(() => {
    const s = scrub();
    if (!s) return;
    const mv = (e: MouseEvent) => props.onChange?.(+(s.base + (e.clientX - s.x) * props.step).toFixed(4));
    const up = () => setScrub(null);
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
    onCleanup(() => {
      window.removeEventListener("mousemove", mv);
      window.removeEventListener("mouseup", up);
    });
  });
  const stepBy = (d: number) => props.onChange?.(+((props.value ?? 0) + d).toFixed(4));
  return (
    <div
      style={sx({
        display: "grid",
        gridTemplateColumns: `${props.labelWidth}px minmax(0, 1fr)`,
        alignItems: "center",
        gap: "7px",
        minHeight: "var(--h-panel-row)",
      })}
    >
      <span
        onMouseDown={(e) => {
          if (!scrubs()) return;
          e.preventDefault();
          setScrub({ x: e.clientX, base: props.value ?? 0 });
        }}
        style={sx({
          fontFamily: "var(--font-mono)",
          fontSize: "9px",
          letterSpacing: "var(--track-prop)",
          textTransform: "uppercase",
          userSelect: "none",
          whiteSpace: "nowrap",
          overflow: "hidden",
          textOverflow: "ellipsis",
          color: scrub() ? "var(--accent-grip)" : "var(--ink-label)",
          cursor: scrubs() ? "ew-resize" : "default",
        })}
      >
        {props.label}
      </span>
      <Show when={numeric()} fallback={<span style={sx({ minWidth: 0 })}>{control()}</span>}>
        <span
          style={sx({
            display: "flex",
            alignItems: "stretch",
            height: "var(--h-panel-row)",
            boxSizing: "border-box",
            borderRadius: "var(--radius)",
            overflow: "hidden",
            background: "var(--well)",
            border: `1px solid ${scrub() ? "var(--accent)" : "var(--well-border)"}`,
            boxShadow: scrub() ? "var(--well-inset-row), 0 0 0 2px var(--accent-ring)" : "var(--well-inset-row)",
          })}
        >
          <span
            style={sx({
              flex: 1,
              display: "flex",
              alignItems: "center",
              justifyContent: "flex-end",
              padding: "0 6px",
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-dense)",
              color: props.mixed ? "var(--ink-disabled)" : "var(--ink-value)",
            })}
          >
            {props.mixed ? "—" : Number(props.value).toFixed(props.precision)}
          </span>
          {props.unit ? (
            <span
              style={sx({
                display: "flex",
                alignItems: "center",
                paddingRight: "5px",
                fontFamily: "var(--font-mono)",
                fontSize: "9px",
                color: "var(--ink-dim)",
              })}
            >
              {props.unit}
            </span>
          ) : null}
          {props.onChange ? (
            <span
              style={sx({ display: "flex", flexDirection: "column", width: "14px", borderLeft: "1px solid var(--well-border)" })}
            >
              <Key
                hollow
                travel={1}
                pad="0"
                fontSize={6}
                block
                faceStyle={{ height: "9px" }}
                disabled={props.mixed}
                onClick={() => stepBy(props.step)}
              >
                ▴
              </Key>
              <Key
                hollow
                travel={1}
                pad="0"
                fontSize={6}
                block
                faceStyle={{ height: "9px" }}
                disabled={props.mixed}
                onClick={() => stepBy(-props.step)}
              >
                ▾
              </Key>
            </span>
          ) : null}
        </span>
      </Show>
    </div>
  );
}
