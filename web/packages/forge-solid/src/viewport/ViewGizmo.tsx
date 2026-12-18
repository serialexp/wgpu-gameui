// Port of components/viewport/ViewGizmo.jsx (Forge DS snapshot 1797569150-6948).
//
// Orientation gizmo for a viewport corner. Click an axis knob to look down it; drag the disc to orbit.
//
// Orbiting re-projects every frame, so the six knobs are fixed elements keyed by axis: a camera
// change moves them (and reorders them back to front) without rebuilding any.

import { createMemo, createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { hudGlass } from "./HudBar.tsx";

const AX = [
  { id: "x", v: [1, 0, 0], c: "var(--axis-x)" },
  { id: "y", v: [0, 1, 0], c: "var(--axis-y)" },
  { id: "z", v: [0, 0, 1], c: "var(--axis-z)" },
];
const rad = (d: number) => (d * Math.PI) / 180;

export interface Projected {
  x: number;
  y: number;
  d: number;
}

// Y-up. yaw spins about Y, pitch tilts about the camera's X. Returns screen x/y (y down) and depth (toward viewer +).
export function project(v: readonly number[], yaw: number, pitch: number): Projected {
  const [x, y, z] = v;
  const cy = Math.cos(rad(yaw));
  const sy = Math.sin(rad(yaw));
  const cp = Math.cos(rad(pitch));
  const sp = Math.sin(rad(pitch));
  const x1 = x * cy - z * sy;
  const z1 = x * sy + z * cy;
  const y2 = y * cp - z1 * sp;
  const z2 = y * sp + z1 * cp;
  return { x: x1, y: -y2, d: z2 };
}

/** Orientation gizmo for a viewport corner (Y-up). Positive axes are filled lettered knobs joined to the centre; negative are hollow rings. Click a knob to look along it; drag the disc to orbit. */
export interface ViewGizmoProps {
  /** Degrees about world Y. */
  yaw?: number;
  /** Degrees, camera tilt. */
  pitch?: number;
  ortho?: boolean;
  /** Named view shown in the caption, e.g. "Top". */
  view?: string | null;
  /** "+x" | "-x" | "+y" | "-y" | "+z" | "-z" */
  onSnap?: (axis: string) => void;
  /** Mouse deltas scaled to degrees. */
  onOrbit?: (dYaw: number, dPitch: number) => void;
  /** Makes the Persp/Ortho caption clickable. */
  onToggleOrtho?: () => void;
  size?: number;
}

const KNOBS = AX.flatMap((a) => [1, -1].map((s) => ({ key: (s > 0 ? "+" : "-") + a.id, a, s })));
const KNOB = Object.fromEntries(KNOBS.map((k) => [k.key, k]));

export function ViewGizmo(rawProps: ViewGizmoProps): JSX.Element {
  const props = mergeProps({ yaw: 35, pitch: 25, ortho: false, size: 84 }, rawProps);
  const [hov, setHov] = createSignal<string | null>(null);
  const [over, setOver] = createSignal(false);
  const [drag, setDrag] = createSignal(false);
  const R = () => props.size / 2 - 11;
  const C = () => props.size / 2;
  const proj = createMemo(() => {
    const out: Record<string, Projected> = {};
    for (const k of KNOBS) out[k.key] = project(k.a.v.map((n) => n * k.s), props.yaw, props.pitch);
    return out;
  });
  // Back to front, so nearer knobs paint over farther ones.
  const order = createMemo(() => KNOBS.map((k) => k.key).sort((m, n) => proj()[m].d - proj()[n].d));
  const down = (e: MouseEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    let lx = e.clientX;
    let ly = e.clientY;
    let moved = false;
    const k = hov();
    const move = (ev: MouseEvent) => {
      const dx = ev.clientX - lx;
      const dy = ev.clientY - ly;
      if (!moved && Math.abs(dx) + Math.abs(dy) < 3) return;
      moved = true;
      setDrag(true);
      lx = ev.clientX;
      ly = ev.clientY;
      props.onOrbit?.(dx * 0.6, dy * 0.6);
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setDrag(false);
      if (!moved && k) props.onSnap?.(k);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  return (
    <div style={{ display: "inline-flex", "flex-direction": "column", "align-items": "center", gap: "4px", "user-select": "none" }}>
      <div
        onMouseDown={down}
        onMouseEnter={() => setOver(true)}
        onMouseLeave={() => {
          setOver(false);
          setHov(null);
        }}
        style={sx({
          position: "relative",
          width: `${props.size}px`,
          height: `${props.size}px`,
          borderRadius: "50%",
          cursor: drag() ? "grabbing" : hov() ? "pointer" : "grab",
          background: over() || drag() ? "rgba(16,20,24,0.5)" : "transparent",
          boxShadow: over() || drag() ? "inset 0 0 0 1px rgba(255,255,255,0.06)" : "none",
          transition: "background var(--dur-fast, 120ms)",
        })}
      >
        <For each={order()}>
          {(key) => {
            const k = KNOB[key];
            const pos = k.s > 0;
            const p = () => proj()[key];
            const h = () => hov() === key;
            const back = () => p().d < -0.05;
            const r = pos ? 8 : 6;
            return (
              <>
                <Show when={pos}>
                  <span
                    style={sx({
                      position: "absolute",
                      left: `${C()}px`,
                      top: `${C() - 1}px`,
                      width: `${Math.max(0, Math.hypot(p().x, p().y) * R() - r)}px`,
                      height: "2px",
                      background: k.a.c,
                      transformOrigin: "0 50%",
                      transform: `rotate(${(Math.atan2(p().y, p().x) * 180) / Math.PI}deg)`,
                      opacity: back() ? 0.55 : 1,
                      pointerEvents: "none",
                    })}
                  />
                </Show>
                <span
                  onMouseEnter={() => setHov(key)}
                  onMouseLeave={() => setHov(null)}
                  title={`View along ${key.toUpperCase()}`}
                  style={sx({
                    position: "absolute",
                    left: `${C() + p().x * R() - r}px`,
                    top: `${C() + p().y * R() - r}px`,
                    width: `${r * 2}px`,
                    height: `${r * 2}px`,
                    boxSizing: "border-box",
                    borderRadius: "50%",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "center",
                    fontFamily: "var(--font-mono)",
                    fontSize: "9px",
                    fontWeight: 700,
                    color: "#0a0d0f",
                    background: pos ? k.a.c : "rgba(10,13,15,0.75)",
                    border: pos ? "1px solid rgba(0,0,0,0.55)" : `1.5px solid ${k.a.c}`,
                    boxShadow: h() ? "0 0 0 2px #f1f5f9, 0 0 8px rgba(255,255,255,0.4)" : "0 1px 2px rgba(0,0,0,0.6)",
                    opacity: back() && !h() ? 0.6 : 1,
                  })}
                >
                  {pos ? (
                    k.a.id.toUpperCase()
                  ) : (
                    <Show when={h()}>
                      <span style={{ color: k.a.c, "font-size": "8px" }}>{`−${k.a.id.toUpperCase()}`}</span>
                    </Show>
                  )}
                </span>
              </>
            );
          }}
        </For>
      </div>
      <span
        onClick={() => props.onToggleOrtho?.()}
        title={props.onToggleOrtho ? (props.ortho ? "Switch to perspective" : "Switch to orthographic") : undefined}
        style={sx(hudGlass, {
          padding: "1px 6px",
          cursor: props.onToggleOrtho ? "pointer" : "default",
          fontFamily: "var(--font-mono)",
          fontSize: "8.5px",
          letterSpacing: "0.12em",
          textTransform: "uppercase",
          color: "var(--ink-muted)",
          whiteSpace: "nowrap",
        })}
      >
        {(props.view ? `${props.view} · ` : "") + (props.ortho ? "Ortho" : "Persp")}
      </span>
    </div>
  );
}
