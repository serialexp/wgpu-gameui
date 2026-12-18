import {
  MeasureLine,
  SelectionMarquee,
  TransformReadout,
  ViewGizmo,
  ViewportStats,
  type ViewportStatsRow,
} from "@aeolun/forge-solid";
import { createStore } from "solid-js/store";
import { GRID, Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/ViewGizmo"];

const SNAP: Record<string, [string, number, number]> = {
  "+x": ["Right", 90, 0],
  "-x": ["Left", -90, 0],
  "+y": ["Top", 0, 90],
  "-y": ["Bottom", 0, -90],
  "+z": ["Front", 0, 0],
  "-z": ["Back", 180, 0],
};
const STATS: ViewportStatsRow[] = [
  { label: "frame", value: "16.4 ms" },
  { label: "draws", value: 1204 },
  { label: "tris", value: 96512, budget: 80000 },
  { label: "selected", value: "Crate_Stack" },
];
const READOUT = [2.5, 0, 0];

export default function ViewGizmoStory() {
  const [cam, setCam] = createStore({ yaw: 35, pitch: 25, view: null as string | null, ortho: false });
  const orbit = (dy: number, dp: number) =>
    setCam({ view: null, yaw: cam.yaw + dy, pitch: Math.max(-89, Math.min(89, cam.pitch + dp)) });
  const snap = (a: string) => {
    const [view, yaw, pitch] = SNAP[a];
    setCam({ view, yaw, pitch, ortho: true });
  };
  return (
    <>
      <Row caption="Viewport overlays · drag the gizmo to orbit, click a knob to snap to that view, click the caption for ortho" align="start">
        <div style={stage(900, 480)}>
          <div style={GRID} />
          <div
            style={{
              position: "absolute",
              left: "300px",
              top: "200px",
              width: "118px",
              height: "70px",
              border: "1px solid var(--accent)",
              "box-shadow": "0 0 0 1px rgba(0,0,0,0.5), 0 0 12px var(--accent-glow)",
            }}
          />
          <div
            style={{
              position: "absolute",
              left: "610px",
              top: "320px",
              width: "90px",
              height: "56px",
              border: "1px solid rgba(255,255,255,0.25)",
            }}
          />
          <div style={{ position: "absolute", left: "12px", top: "12px" }}>
            <ViewportStats rows={STATS} />
          </div>
          <div style={{ position: "absolute", right: "10px", top: "10px" }}>
            <ViewGizmo
              yaw={cam.yaw}
              pitch={cam.pitch}
              ortho={cam.ortho}
              view={cam.view}
              onOrbit={orbit}
              onSnap={snap}
              onToggleOrtho={() => setCam("ortho", !cam.ortho)}
            />
          </div>
          <TransformReadout mode="move" axis="x" values={READOUT} snap="0.5 m" x={418} y={202} />
          <SelectionMarquee x0={580} y0={295} x1={740} y1={400} mode="add" count={2} />
          <MeasureLine a={{ x: 140, y: 390 }} b={{ x: 330, y: 300 }} label="4.25 m" snapped={[true, false]} />
        </div>
      </Row>
      <Row caption="Sizes · read-only (no handlers: no hover, no caption toggle)">
        <div style={{ ...stage(320, 150), display: "flex", "align-items": "center", "justify-content": "space-around" }}>
          <ViewGizmo size={64} yaw={-120} pitch={40} />
          <ViewGizmo yaw={0} pitch={90} ortho view="Top" />
          <ViewGizmo size={110} yaw={200} pitch={-15} />
        </div>
      </Row>
    </>
  );
}
