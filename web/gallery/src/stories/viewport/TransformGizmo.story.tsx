import {
  HudBar,
  HudKey,
  HudSelect,
  type HudSelectOption,
  HudSep,
  project,
  TransformGizmo,
  type TransformEvent,
  TransformReadout,
  ViewGizmo,
} from "@aeolun/forge-solid";
import { createMemo, createSignal, Index, onCleanup, onMount, Show } from "solid-js";
import { createStore } from "solid-js/store";
import { GRID, Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/TransformGizmo"];

const rad = (d: number) => (d * Math.PI) / 180;
type V3 = number[];
// Rotate vector v about unit axis k by deg (Rodrigues).
function rotV(v: V3, k: V3, deg: number): V3 {
  const c = Math.cos(rad(deg));
  const s = Math.sin(rad(deg));
  const d = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
  const cr = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
  return [0, 1, 2].map((i) => v[i] * c + cr[i] * s + k[i] * d * (1 - c));
}
const UPP = 0.02;
const ID: V3[] = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
const SNAP: Record<string, [string, number, number]> = {
  "+x": ["Right", 90, 0],
  "-x": ["Left", -90, 0],
  "+y": ["Top", 0, 90],
  "-y": ["Bottom", 0, -90],
  "+z": ["Front", 0, 0],
  "-z": ["Back", 180, 0],
};
const SNAPS = { move: 0.5, rotate: 15, scale: 0.25 };
const SNAP_LABEL: Record<string, string> = { move: "0.5 m", rotate: "15°", scale: "0.25×" };
const NO_SNAP = {};
const SPACES: HudSelectOption[] = [
  { value: "world", label: "World" },
  { value: "local", label: "Local" },
];
const EDGES = [
  [0, 1],
  [2, 3],
  [4, 5],
  [6, 7],
  [0, 2],
  [1, 3],
  [4, 6],
  [5, 7],
  [0, 4],
  [1, 5],
  [2, 6],
  [3, 7],
];
interface Obj {
  pos: V3;
  rot: V3[];
  scl: V3;
}
const fresh = (): Obj => ({ pos: [0, 0, 0], rot: ID.map((v) => rotV(v, [0, 1, 0], 20)), scl: [1.6, 1, 1.2] });
const W = 900;
const H = 560;
const CX = W / 2 - 20;
const CY = H / 2 + 10;
const axisName = (h: string) => (/^[xyz]{1,2}$/.test(h) ? h : undefined);

export default function TransformGizmoStory() {
  const [mode, setMode] = createSignal<"move" | "rotate" | "scale">("move");
  const [local, setLocal] = createSignal(false);
  const [snap, setSnap] = createSignal(false);
  const [cam, setCam] = createStore({ yaw: 35, pitch: 25, view: null as string | null });
  const [obj, setObj] = createSignal<Obj>(fresh());
  const [live, setLive] = createSignal<TransformEvent | null>(null);
  const [mouse, setMouse] = createSignal({ x: 0, y: 0 });
  let base: Obj = obj();
  let box: HTMLDivElement | undefined;
  onMount(() => {
    const k = (e: KeyboardEvent) => {
      if ((e.target as Element).closest?.("input,textarea")) return;
      const m = ({ w: "move", e: "rotate", r: "scale" } as const)[e.key.toLowerCase() as "w" | "e" | "r"];
      if (m && !e.ctrlKey && !e.metaKey) setMode(m);
    };
    window.addEventListener("keydown", k);
    onCleanup(() => window.removeEventListener("keydown", k));
  });
  const scr = (p: V3) => {
    const q = project(p, cam.yaw, cam.pitch);
    return { x: CX + q.x / UPP, y: CY + q.y / UPP };
  };
  const piv = createMemo(() => scr(obj().pos));
  // Scale always runs along local axes (world-space scale would shear a rotated object).
  const basis = createMemo(() => (local() || mode() === "scale" ? obj().rot : ID));
  const onT = (ev: TransformEvent) => {
    if (ev.phase === "start") base = obj();
    const b = base;
    if (ev.phase === "end") {
      setLive(null);
      return;
    }
    const v = ev.value;
    const bs = basis();
    if (ev.mode === "move") {
      const m = v as number[];
      const dw = ev.handle === "free" ? m : [0, 1, 2].map((j) => bs[0][j] * m[0] + bs[1][j] * m[1] + bs[2][j] * m[2]);
      setObj({ ...b, pos: b.pos.map((p, j) => p + dw[j]) });
    } else if (ev.mode === "rotate") {
      const toward = [0, 1, 2].map((i) => project(ID[i], cam.yaw, cam.pitch).d);
      const axis = ev.handle === "view" ? toward : bs["xyz".indexOf(ev.handle)];
      setObj({ ...b, rot: b.rot.map((r) => rotV(r, axis, v as number)) });
    } else {
      setObj({ ...b, scl: b.scl.map((s, j) => s * (v as number[])[j]) });
    }
    setLive(ev);
  };
  // Wire box for the selection.
  const corners = createMemo(() => {
    const o = obj();
    const out: { x: number; y: number }[] = [];
    for (let i = 0; i < 8; i++) {
      const l = [i & 1 ? 0.5 : -0.5, i & 2 ? 0.5 : -0.5, i & 4 ? 0.5 : -0.5].map((c, j) => c * o.scl[j]);
      out.push(scr([0, 1, 2].map((j) => o.pos[j] + o.rot[0][j] * l[0] + o.rot[1][j] * l[1] + o.rot[2][j] * l[2])));
    }
    return out;
  });
  const readoutValues = (ev: TransformEvent) =>
    ev.mode === "rotate"
      ? [ev.value as number]
      : ev.mode === "scale" && ev.handle === "uniform"
        ? [(ev.value as number[])[0]]
        : (ev.value as number[]);
  const snapCfg = () => (snap() ? SNAPS : NO_SNAP);
  const track = (e: MouseEvent) => {
    const r = (box as HTMLDivElement).getBoundingClientRect();
    setMouse({ x: e.clientX - r.left, y: e.clientY - r.top });
  };
  return (
    <Row caption="TransformGizmo · drag an arrow, plane, ring or the centre · W / E / R switch modes" align="start">
      <div
        ref={box}
        onMouseMove={track}
        style={stage(W, H)}
      >
        <div style={GRID} />
        <svg width={W} height={H} style={{ position: "absolute", left: "0", top: "0", "pointer-events": "none" }}>
          <Index each={EDGES}>
            {(e) => (
              <line
                x1={corners()[e()[0]].x}
                y1={corners()[e()[0]].y}
                x2={corners()[e()[1]].x}
                y2={corners()[e()[1]].y}
                stroke="var(--accent)"
                stroke-width="1.25"
                stroke-opacity="0.9"
              />
            )}
          </Index>
        </svg>
        <TransformGizmo
          mode={mode()}
          x={piv().x}
          y={piv().y}
          yaw={cam.yaw}
          pitch={cam.pitch}
          basis={basis()}
          unitsPerPx={UPP}
          snap={snapCfg()}
          onTransform={onT}
        />
        <Show when={live()}>
          {(ev) => (
            <TransformReadout
              mode={ev().mode}
              axis={axisName(ev().handle)}
              values={readoutValues(ev())}
              snap={snap() ? SNAP_LABEL[ev().mode] : null}
              x={mouse().x + 18}
              y={mouse().y + 14}
            />
          )}
        </Show>
        <div style={{ position: "absolute", left: "12px", top: "12px" }}>
          <HudBar>
            <HudKey on={mode() === "move"} title="Move · W" onClick={() => setMode("move")}>
              Move
            </HudKey>
            <HudKey on={mode() === "rotate"} title="Rotate · E" onClick={() => setMode("rotate")}>
              Rotate
            </HudKey>
            <HudKey on={mode() === "scale"} title="Scale · R" onClick={() => setMode("scale")}>
              Scale
            </HudKey>
            <HudSep />
            <HudSelect
              title="Transform space"
              value={local() ? "local" : "world"}
              options={SPACES}
              onChange={(v) => setLocal(v === "local")}
            />
            <HudKey on={snap()} title="Snap · 0.5 m · 15° · 0.25×" onClick={() => setSnap(!snap())}>
              Snap
            </HudKey>
            <HudSep />
            <HudKey title="Reset transform" onClick={() => setObj(fresh())}>
              Reset
            </HudKey>
          </HudBar>
        </div>
        <div style={{ position: "absolute", right: "10px", top: "10px" }}>
          <ViewGizmo
            yaw={cam.yaw}
            pitch={cam.pitch}
            view={cam.view}
            onOrbit={(dy, dp) =>
              setCam({ view: null, yaw: cam.yaw + dy, pitch: Math.max(-89, Math.min(89, cam.pitch + dp)) })
            }
            onSnap={(a) => {
              const [view, yaw, pitch] = SNAP[a];
              setCam({ view, yaw, pitch });
            }}
          />
        </div>
      </div>
    </Row>
  );
}
