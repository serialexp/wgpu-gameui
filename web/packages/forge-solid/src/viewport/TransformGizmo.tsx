// Port of components/viewport/TransformGizmo.jsx (Forge DS snapshot 1797569150-6948).
//
// Manipulator drawn at the selection's pivot. Owns hit-testing and drag maths; reports totals since drag start.
//
// What depends on the camera (axis images, plane quads, the rings' 73-point paths) is a memo of the
// camera props, built once per camera change; a drag frame only redraws the drag's own marks (the
// move ghost, the rotate wedge). Handles are fixed elements keyed by axis, so a camera change moves
// and reorders them without rebuilding any.

import { createEffect, createMemo, createSignal, For, type JSX, mergeProps, onCleanup, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { project } from "./ViewGizmo.tsx";

export type GizmoMode = "move" | "rotate" | "scale";
/** Axis "x" | "y" | "z"; plane "xy" | "xz" | "yz" (move); "free" centre (move, screen plane); "uniform" centre (scale); "view" outer ring (rotate, about the view axis). */
export type GizmoHandle = string;

export interface TransformEvent {
  phase: "start" | "drag" | "end";
  mode: GizmoMode;
  handle: GizmoHandle;
  /** Total since drag start, already snapped.
   * move: [dx, dy, dz] — along `basis` for axis/plane handles, world for "free".
   * rotate: degrees, right-hand about the axis (view: about the axis toward the viewer).
   * scale: [sx, sy, sz] factors along `basis`. */
  value: number[] | number;
}

/** Move / rotate / scale manipulator drawn at the pivot. Absolutely positioned: x/y is the pivot in viewport px. */
export interface TransformGizmoProps {
  mode?: GizmoMode;
  x?: number;
  y?: number;
  /** Camera, same convention as ViewGizmo. */
  yaw?: number;
  pitch?: number;
  /** Local axes as three world unit vectors. Default world axes. */
  basis?: number[][];
  /** Axis length in px. Default 92. */
  size?: number;
  /** World units per screen px at the pivot. Default 0.02. */
  unitsPerPx?: number;
  snap?: { move?: number; rotate?: number; scale?: number };
  /** Force a handle hot (e.g. while an X/Y/Z key constraint is held). */
  active?: GizmoHandle | null;
  onTransform?: (e: TransformEvent) => void;
  onHover?: (handle: GizmoHandle | null) => void;
}

const AXES = [
  { id: "x", c: "var(--axis-x)" },
  { id: "y", c: "var(--axis-y)" },
  { id: "z", c: "var(--axis-z)" },
];
const PLANES: [string, string][] = [
  ["x", "y"],
  ["x", "z"],
  ["y", "z"],
];
const HOT = "var(--accent-match)";
const ID = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
const idx: Record<string, number> = { x: 0, y: 1, z: 2 };
const dot2 = (a: Pt, b: Pt) => a.x * b.x + a.y * b.y;
const q = (v: number, s?: number) => (s ? Math.round(v / s) * s : v);
const P = 26; // padding round the gizmo for caps and the view ring

interface Pt {
  x: number;
  y: number;
}
interface RingPt extends Pt {
  d: number;
}
interface AxisImage {
  id: string;
  c: string;
  i: number;
  /** Screen image of the local axis at full gizmo length, px, y down. */
  s: Pt;
  d: number;
  len: number;
}
/** What a drag reads: the camera as it was when the drag started (upstream closes over that render). */
interface Frame {
  R: number;
  C: number;
  basis: number[][];
  yaw: number;
  pitch: number;
  ax: AxisImage[];
  scr: { x: number; y: number; d: number }[];
}
interface DragState {
  handle: GizmoHandle;
  mode: GizmoMode;
  a0: number;
  t0?: number;
  last?: number[] | number;
  off?: Pt;
  sweep?: number;
  k?: number;
  f?: number[];
}

// Point on the ring perpendicular to local axis i at in-plane angle t (u × v = axis, so +t is a right-hand turn).
function ringAt(f: Frame, i: number, t: number): RingPt {
  const u = f.basis[(i + 1) % 3];
  const v = f.basis[(i + 2) % 3];
  const w = [0, 1, 2].map((j) => u[j] * Math.cos(t) + v[j] * Math.sin(t));
  const p = project(w, f.yaw, f.pitch);
  return { x: f.C + p.x * f.R, y: f.C + p.y * f.R, d: p.d };
}

function ringPts(f: Frame, i: number): RingPt[] {
  const out: RingPt[] = [];
  for (let k = 0; k <= 72; k++) out.push(ringAt(f, i, (k / 72) * Math.PI * 2));
  return out;
}

// The visible (front) or hidden (back) stretches of a ring as one path.
function ringPath(pts: RingPt[], front: boolean): string {
  let s = "";
  let pen = false;
  for (const p of pts) {
    const vis = front ? p.d >= -0.02 : p.d <= 0.02;
    if (vis) {
      s += `${(pen ? "L" : "M") + p.x.toFixed(1)} ${p.y.toFixed(1)}`;
      pen = true;
    } else pen = false;
  }
  return s;
}

export function TransformGizmo(rawProps: TransformGizmoProps): JSX.Element {
  const props = mergeProps(
    {
      mode: "move" as GizmoMode,
      x: 0,
      y: 0,
      yaw: 35,
      pitch: 25,
      basis: ID,
      size: 92,
      unitsPerPx: 0.02,
      snap: {} as NonNullable<TransformGizmoProps["snap"]>,
    },
    rawProps,
  );
  const [hov, setHov] = createSignal<GizmoHandle | null>(null);
  const [drag, setDrag] = createSignal<DragState | null>(null);
  let svg: SVGSVGElement | undefined;
  const active = () => props.active ?? drag()?.handle ?? null;
  const hot = (h: string) => (active() ? active() === h : hov() === h);
  const W = () => (props.size + P) * 2;
  const C = () => props.size + P;

  const frame = createMemo<Frame>(() => {
    const R = props.size;
    const basis = props.basis;
    const yaw = props.yaw;
    const pitch = props.pitch;
    const ax = AXES.map((a, i) => {
      const p = project(basis[i], yaw, pitch);
      return { ...a, i, s: { x: p.x * R, y: p.y * R }, d: p.d, len: Math.hypot(p.x, p.y) };
    });
    // World vector for a screen delta (inverse of the camera rotation).
    const scr = ID.map((v) => project(v, yaw, pitch));
    return { R, C: R + P, basis, yaw, pitch, ax, scr };
  });
  const order = createMemo(() => [...frame().ax].sort((m, n) => m.d - n.d).map((a) => a.id)); // back to front
  // A plane handle's quad, or null while the plane is edge-on.
  const planeQuad = (m: string, n: string): string | null => {
    const f = frame();
    const A = f.ax[idx[m]];
    const B = f.ax[idx[n]];
    const area = Math.abs(A.s.x * B.s.y - A.s.y * B.s.x) / (f.R * f.R);
    if (area < 0.08) return null; // plane edge-on
    const k = 0.22;
    const l = 0.42;
    const pt = (u: number, v: number) => `${f.C + A.s.x * u + B.s.x * v},${f.C + A.s.y * u + B.s.y * v}`;
    return [pt(k, k), pt(l, k), pt(l, l), pt(k, l)].join(" ");
  };
  const rings = createMemo(() => {
    if (props.mode !== "rotate") return null;
    const f = frame();
    return AXES.map((_, i) => {
      const pts = ringPts(f, i);
      return { back: ringPath(pts, false), front: ringPath(pts, true) };
    });
  });

  // Screen offset of a world/basis move, so the start ghost sits where the pivot was.
  const offOf = (f: Frame, upp: number, handle: GizmoHandle, v: number[]): Pt =>
    handle === "free"
      ? {
          x: f.scr.reduce((a, p, i) => a + p.x * v[i], 0) / upp,
          y: f.scr.reduce((a, p, i) => a + p.y * v[i], 0) / upp,
        }
      : {
          x: f.ax.reduce((a, A, i) => a + A.s.x * v[i], 0) / (f.R * upp),
          y: f.ax.reduce((a, A, i) => a + A.s.y * v[i], 0) / (f.R * upp),
        };
  const hover = (h: GizmoHandle | null) => {
    if (drag()) return;
    setHov(h);
    props.onHover?.(h);
  };

  const start = (e: MouseEvent, handle: GizmoHandle) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const box = (svg as SVGSVGElement).getBoundingClientRect();
    const cx = box.left + box.width / 2;
    const cy = box.top + box.height / 2;
    const x0 = e.clientX;
    const y0 = e.clientY;
    const a0 = Math.atan2(y0 - cy, x0 - cx);
    let unwrap = 0;
    let prev = a0;
    const f = frame();
    const mode = props.mode;
    const upp = props.unitsPerPx;
    const snap = props.snap;
    const R = f.R;
    const st: DragState = { handle, mode, a0 };
    if (mode === "rotate" && handle !== "view") {
      const gx = x0 - cx + f.C;
      const gy = y0 - cy + f.C;
      let best = 1e9;
      for (let k = 0; k < 144; k++) {
        const t = (k / 144) * Math.PI * 2;
        const p = ringAt(f, idx[handle], t);
        if (p.d < -0.02) continue;
        const dd = (p.x - gx) ** 2 + (p.y - gy) ** 2;
        if (dd < best) {
          best = dd;
          st.t0 = t;
        }
      }
    }
    setDrag(st);
    const emit = (phase: TransformEvent["phase"], value: number[] | number) =>
      props.onTransform?.({ phase, mode, handle, value });
    const zero = () => (mode === "scale" ? [1, 1, 1] : mode === "rotate" ? 0 : [0, 0, 0]);
    emit("start", zero());
    const move = (ev: MouseEvent) => {
      const dl = { x: ev.clientX - x0, y: ev.clientY - y0 };
      let value: number[] | number;
      if (mode === "rotate") {
        const a = Math.atan2(ev.clientY - cy, ev.clientX - cx);
        let da = a - prev;
        if (da > Math.PI) da -= 2 * Math.PI;
        if (da < -Math.PI) da += 2 * Math.PI;
        unwrap += da;
        prev = a;
        const k = handle === "view" ? -1 : -Math.sign(f.ax[idx[handle]].d || 1);
        value = q(((unwrap * 180) / Math.PI) * k, snap.rotate);
        setDrag({ ...st, sweep: value, k });
      } else if (mode === "move") {
        let v: number[];
        if (handle === "free") v = f.scr.map((p) => q((p.x * dl.x + p.y * dl.y) * upp, snap.move));
        else if (handle.length === 1) {
          const a = f.ax[idx[handle]];
          const t = a.len < 0.05 ? 0 : (dot2(dl, a.s) / dot2(a.s, a.s)) * R * upp;
          v = [0, 0, 0];
          v[idx[handle]] = q(t, snap.move);
        } else {
          const A = f.ax[idx[handle[0]]].s;
          const B = f.ax[idx[handle[1]]].s;
          const det = A.x * B.y - A.y * B.x;
          v = [0, 0, 0];
          if (Math.abs(det) > 1) {
            v[idx[handle[0]]] = q(((dl.x * B.y - dl.y * B.x) / det) * R * upp, snap.move);
            v[idx[handle[1]]] = q(((A.x * dl.y - A.y * dl.x) / det) * R * upp, snap.move);
          }
        }
        value = v;
        setDrag({ ...st, off: offOf(f, upp, handle, v) });
      } else {
        let v: number[];
        if (handle === "uniform") {
          const s = q(Math.max(0.01, 1 + (dl.x - dl.y) / R), snap.scale);
          v = [s, s, s];
        } else {
          const a = f.ax[idx[handle]];
          const s = q(Math.max(0.01, 1 + (a.len < 0.05 ? 0 : dot2(dl, a.s) / dot2(a.s, a.s))), snap.scale);
          v = [1, 1, 1];
          v[idx[handle]] = s;
        }
        value = v;
        setDrag({ ...st, f: v });
      }
      emit("drag", value);
      st.last = value;
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      emit("end", st.last ?? zero());
      setDrag(null);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  const dragging = createMemo(() => !!drag());
  createEffect(() => {
    if (!dragging()) return;
    const b = document.body.style.cursor;
    document.body.style.cursor = "grabbing";
    onCleanup(() => {
      document.body.style.cursor = b;
    });
  });
  const H = (): SxStyle => ({ pointerEvents: "auto", cursor: dragging() ? "grabbing" : "pointer" });
  const dim = (a: AxisImage) => a.len < 0.12; // axis points at the camera: fade, don't hide
  const handlers = (h: string) => ({
    "data-gizmo-handle": h,
    onMouseDown: (e: MouseEvent) => start(e, h),
    onMouseEnter: () => hover(h),
    onMouseLeave: () => hover(null),
  });

  const ghost = () => {
    const dr = drag();
    return dr && props.mode === "move" && dr.off ? dr.off : null;
  };
  const wedge = createMemo(() => {
    const dr = drag();
    if (!dr || dr.sweep === undefined || dr.sweep === 0) return null;
    const f = frame();
    const sw = (dr.sweep * Math.PI) / 180;
    const n = Math.max(2, Math.ceil(Math.abs(sw) / (Math.PI / 36)));
    const pts: Pt[] = [];
    const col = dr.handle === "view" ? "rgba(241,245,249,1)" : AXES[idx[dr.handle]].c;
    if (dr.handle === "view") {
      // Screen-space sector on the outer ring (view axis is always face-on).
      const r = f.R + 14;
      for (let k = 0; k <= n; k++) {
        const t = dr.a0 + (sw * (dr.k ?? 1) * k) / n;
        pts.push({ x: f.C + Math.cos(t) * r, y: f.C + Math.sin(t) * r });
      }
    } else {
      // Sector in the ring's own plane, from the grab angle, projected — sits on the ellipse at any camera.
      const i = idx[dr.handle];
      const t0 = dr.t0 ?? 0;
      for (let k = 0; k <= n; k++) pts.push(ringAt(f, i, t0 + (sw * k) / n));
    }
    const d = `M${f.C} ${f.C}${pts.map((p) => ` L${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join("")} Z`;
    return { d, col, p0: pts[0], p1: pts[pts.length - 1] };
  });

  const Axis = (p: { id: string }) => {
    const a = () => frame().ax[idx[p.id]];
    const on = () => hot(p.id);
    const col = () => (on() ? HOT : a().c);
    const ex = () => C() + a().s.x;
    const ey = () => C() + a().s.y;
    const ang = () => (Math.atan2(a().s.y, a().s.x) * 180) / Math.PI;
    const cap = () => `translate(${ex()},${ey()}) rotate(${ang()})`;
    return (
      <g opacity={active() && !on() ? 0.2 : dim(a()) ? 0.35 : 1} {...handlers(p.id)} style={sx(H())}>
        <line x1={C() + a().s.x * 0.16} y1={C() + a().s.y * 0.16} x2={ex()} y2={ey()} stroke="transparent" stroke-width="14" />
        <line
          x1={C() + a().s.x * 0.16}
          y1={C() + a().s.y * 0.16}
          x2={ex()}
          y2={ey()}
          stroke={col()}
          stroke-width={on() ? 3 : 2}
          stroke-linecap="round"
        />
        <Show
          when={props.mode === "move"}
          fallback={<rect x="-5" y="-5" width="10" height="10" fill={col()} stroke="rgba(0,0,0,0.5)" stroke-width="0.75" transform={cap()} />}
        >
          <polygon points="0,-5 15,0 0,5" fill={col()} stroke="rgba(0,0,0,0.5)" stroke-width="0.75" transform={cap()} />
        </Show>
        <text
          x={ex() + (a().s.x / (a().len * props.size || 1)) * 24}
          y={ey() + (a().s.y / (a().len * props.size || 1)) * 24 + 3.5}
          text-anchor="middle"
          style={sx({ fontFamily: "var(--font-mono)", fontSize: "10px", fontWeight: 700, fill: col(), pointerEvents: "none" })}
        >
          {p.id.toUpperCase()}
        </text>
      </g>
    );
  };

  const centre = () => (props.mode === "move" ? "free" : "uniform");

  return (
    <svg
      ref={svg}
      width={W()}
      height={W()}
      viewBox={`0 0 ${W()} ${W()}`}
      style={sx({
        position: "absolute",
        left: `${props.x - C()}px`,
        top: `${props.y - C()}px`,
        overflow: "visible",
        pointerEvents: "none",
        zIndex: "var(--z-overlay)",
        userSelect: "none",
        filter: "drop-shadow(0 1px 1px rgba(0,0,0,0.7))",
      })}
    >
      <Show when={props.mode !== "rotate"}>
        <Show when={ghost()}>
          {(o) => (
            <g data-gizmo-ghost="" style={{ "pointer-events": "none" }}>
              <line
                x1={C() - o().x}
                y1={C() - o().y}
                x2={C()}
                y2={C()}
                stroke="rgba(241,245,249,0.5)"
                stroke-width="1"
                stroke-dasharray="3 3"
              />
              <circle cx={C() - o().x} cy={C() - o().y} r="3" fill="none" stroke="rgba(241,245,249,0.6)" />
            </g>
          )}
        </Show>
        <Show when={props.mode === "move"}>
          <For each={PLANES}>
            {([m, n]) => {
              const h = m + n;
              const third = AXES.find((a) => a.id !== m && a.id !== n)?.c ?? "";
              const quad = createMemo(() => planeQuad(m, n));
              return (
                <Show when={quad() !== null}>
                  <polygon
                      points={quad() ?? ""}
                      {...handlers(h)}
                      style={sx(H(), {
                        fill: hot(h) ? HOT : third,
                        fillOpacity: hot(h) ? 0.55 : 0.28,
                        stroke: hot(h) ? HOT : third,
                        strokeWidth: 1,
                        opacity: active() && !hot(h) ? 0.25 : 1,
                      })}
                    />
                </Show>
              );
            }}
          </For>
        </Show>
        <For each={order()}>{(id) => <Axis id={id} />}</For>
        <rect
          data-gizmo-handle={centre()}
          x={C() - 6}
          y={C() - 6}
          width="12"
          height="12"
          onMouseDown={(e) => start(e, centre())}
          onMouseEnter={() => hover(centre())}
          onMouseLeave={() => hover(null)}
          style={sx(H(), {
            fill: hot(centre()) ? HOT : props.mode === "scale" ? "rgba(241,245,249,0.85)" : "rgba(241,245,249,0.12)",
            stroke: hot(centre()) ? HOT : "rgba(241,245,249,0.85)",
            strokeWidth: 1.25,
            opacity: active() && !hot(centre()) ? 0.25 : 1,
          })}
        />
      </Show>
      <Show when={rings()}>
        {(rs) => (
          <>
            <Show when={wedge()}>
              {(w) => (
                <g data-gizmo-wedge="" style={{ "pointer-events": "none" }}>
                  <path
                    d={w().d}
                    fill={w().col}
                    fill-opacity="0.16"
                    stroke={w().col}
                    stroke-opacity="0.6"
                    stroke-width="1"
                    stroke-linejoin="round"
                  />
                  <line x1={C()} y1={C()} x2={w().p0.x} y2={w().p0.y} stroke="rgba(241,245,249,0.45)" stroke-dasharray="3 3" />
                  <line x1={C()} y1={C()} x2={w().p1.x} y2={w().p1.y} stroke="rgba(241,245,249,0.9)" />
                </g>
              )}
            </Show>
            {/* Back halves first (dim, not grabbable), then front halves. */}
            <For each={AXES}>
              {(a, i) => (
                <Show when={!(active() && !hot(a.id))}>
                  <path
                    d={rs()[i()].back}
                    fill="none"
                    stroke={hot(a.id) ? HOT : a.c}
                    stroke-width="1.5"
                    opacity="0.28"
                    style={{ "pointer-events": "none" }}
                  />
                </Show>
              )}
            </For>
            <circle
              cx={C()}
              cy={C()}
              r={props.size}
              fill="rgba(10,13,15,0.12)"
              stroke="rgba(241,245,249,0.14)"
              stroke-width="1"
              style={{ "pointer-events": "none" }}
            />
            <g {...handlers("view")} style={sx(H())} opacity={active() && !hot("view") ? 0.2 : 1}>
              <circle cx={C()} cy={C()} r={props.size + 14} fill="none" stroke="transparent" stroke-width="12" />
              <circle
                cx={C()}
                cy={C()}
                r={props.size + 14}
                fill="none"
                stroke={hot("view") ? HOT : "rgba(241,245,249,0.7)"}
                stroke-width={hot("view") ? 2.5 : 1.5}
              />
            </g>
            <For each={AXES}>
              {(a, i) => (
                <g {...handlers(a.id)} style={sx(H())} opacity={active() && !hot(a.id) ? 0.2 : 1}>
                  <path d={rs()[i()].front} fill="none" stroke="transparent" stroke-width="12" />
                  <path
                    d={rs()[i()].front}
                    fill="none"
                    stroke={hot(a.id) ? HOT : a.c}
                    stroke-width={hot(a.id) ? 3 : 2}
                    stroke-linecap="round"
                  />
                </g>
              )}
            </For>
            <circle cx={C()} cy={C()} r="2.5" fill="rgba(241,245,249,0.9)" style={{ "pointer-events": "none" }} />
          </>
        )}
      </Show>
    </svg>
  );
}
