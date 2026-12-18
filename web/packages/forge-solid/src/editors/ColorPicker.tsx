// Port of components/editors/ColorPicker.jsx (Forge DS snapshot 1797569150-6948).
//
// SV plane + hue strip + swatch/hex well. value = { h: 0–360, s: 0–1, v: 0–1 }.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useDrag } from "../forms/useDrag.ts";

export interface Hsv {
  h: number;
  s: number;
  v: number;
}

/** `#RRGGBB` (upper case, as the picker's well shows it) for an HSV colour. */
export function hsvHex(h: number, s: number, v: number): string {
  const f = (n: number) => {
    const k = (n + h / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255)
      .toString(16)
      .padStart(2, "0");
  };
  return `#${f(5)}${f(3)}${f(1)}`.toUpperCase();
}

/** SV plane, hue strip, swatch + hex well. */
export interface ColorPickerProps {
  value?: Hsv;
  onChange?: (v: Hsv) => void;
}

export function ColorPicker(rawProps: ColorPickerProps): JSX.Element {
  const props = mergeProps({ value: { h: 190, s: 0.6, v: 0.7 } as Hsv }, rawProps);
  let plane: HTMLDivElement | undefined;
  let strip: HTMLDivElement | undefined;
  const set = (p: Partial<Hsv>) => props.onChange?.({ ...props.value, ...p });
  const clamp = (x: number) => Math.min(1, Math.max(0, x));
  const [svDrag, svStart] = useDrag((e) => {
    if (!plane) return;
    const r = plane.getBoundingClientRect();
    set({ s: clamp((e.clientX - r.left) / r.width), v: 1 - clamp((e.clientY - r.top) / r.height) });
  });
  const [hDrag, hStart] = useDrag((e) => {
    if (!strip) return;
    const r = strip.getBoundingClientRect();
    set({ h: clamp((e.clientX - r.left) / r.width) * 360 });
  });
  const hex = () => hsvHex(props.value.h, props.value.s, props.value.v);
  const hs = () => (svDrag() ? 13 : 11);
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "10px" })}>
      <div
        ref={plane}
        onMouseDown={svStart}
        style={sx({
          position: "relative",
          height: "92px",
          borderRadius: "var(--radius)",
          cursor: "crosshair",
          border: "1px solid rgba(0,0,0,0.7)",
          boxShadow: "inset 0 1px 4px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.07)",
          background: `linear-gradient(180deg, rgba(0,0,0,0) 0%, #000 100%), linear-gradient(90deg, #fff 0%, hsl(${props.value.h}, 100%, 50%) 100%)`,
        })}
      >
        <div
          data-cp-sv=""
          style={sx({
            position: "absolute",
            left: `${props.value.s * 100}%`,
            top: `${(1 - props.value.v) * 100}%`,
            width: `${hs()}px`,
            height: `${hs()}px`,
            marginLeft: `${-(hs() / 2 + 0.5)}px`,
            marginTop: `${-(hs() / 2 + 0.5)}px`,
            borderRadius: "50%",
            background: hex(),
            border: "2px solid #f1f5f9",
            boxSizing: "border-box",
            boxShadow: svDrag()
              ? "0 0 0 2px rgba(0,0,0,0.6), 0 2px 6px rgba(0,0,0,0.7)"
              : "0 0 0 1px rgba(0,0,0,0.6), 0 1px 3px rgba(0,0,0,0.6)",
          })}
        />
      </div>
      <div
        ref={strip}
        onMouseDown={hStart}
        style={sx({
          position: "relative",
          height: "11px",
          borderRadius: "var(--radius)",
          border: "1px solid rgba(0,0,0,0.7)",
          cursor: "pointer",
          boxShadow: "inset 0 1px 3px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.07)",
          background: "linear-gradient(90deg, #ff0000, #ffff00, #00ff00, #00ffff, #0000ff, #ff00ff, #ff0000)",
        })}
      >
        <div
          data-cp-hue=""
          style={sx({
            position: "absolute",
            top: "-2px",
            bottom: "-2px",
            left: `${(props.value.h / 360) * 100}%`,
            width: "7px",
            marginLeft: "-3px",
            borderRadius: "var(--radius)",
            background: "linear-gradient(180deg, #f1f5f9, #c6ced5)",
            border: "1px solid rgba(0,0,0,0.65)",
            boxShadow: hDrag()
              ? "inset 0 1px 2px rgba(0,0,0,0.4), 0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.3)"
              : "inset 0 1px 0 rgba(255,255,255,0.8), 0 1px 3px rgba(0,0,0,0.6)",
          })}
        />
      </div>
      <div style={sx({ display: "flex", alignItems: "center", gap: "7px" })}>
        <span
          style={sx({
            display: "block",
            width: "26px",
            height: "26px",
            borderRadius: "var(--radius)",
            background: hex(),
            border: "1px solid var(--edge-hard)",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), 0 1px 3px rgba(0,0,0,0.5)",
          })}
        />
        <span
          style={sx({
            flex: 1,
            display: "flex",
            alignItems: "center",
            padding: "5px 7px",
            borderRadius: "var(--radius)",
            background: "var(--well)",
            border: "1px solid var(--well-border)",
            boxShadow: "var(--well-inset)",
            fontFamily: "var(--font-mono)",
            fontSize: "11px",
            color: "var(--ink-value)",
          })}
        >
          {hex()}
        </span>
      </div>
    </div>
  );
}
