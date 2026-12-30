import { DockPanel, Timeline, type TimelineMarker, type TimelineTrack } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["timeline/Timeline"];

const k = (...ts: (number | { t: number; interp?: "ease" | "linear" | "hold" })[]) => ts.map((t) => (typeof t === "number" ? { t } : t));
const TRACKS: TimelineTrack[] = [
  { id: "cam", label: "Camera_Main", group: true },
  { id: "cam.pos", label: "Position", depth: 1, keys: k(0, 36, 72, { t: 120, interp: "linear" }, 168) },
  { id: "cam.rot", label: "Rotation", depth: 1, keys: k(0, 72, 168) },
  { id: "cam.fov", label: "Field of View", depth: 1, keys: k(96, 120) },
  { id: "door", label: "Door_A", group: true },
  { id: "door.open", label: "Open", depth: 1, keys: k({ t: 40, interp: "hold" }, 48, 64) },
  { id: "door.sfx", label: "Creak SFX", depth: 1, muted: true, keys: k({ t: 48, interp: "hold" }, 60) },
  { id: "hero", label: "Hero", group: true },
  {
    id: "hero.sprite",
    label: "Sprite Frame",
    depth: 1,
    keys: [0, 6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72].map((t) => ({ t, interp: "hold" as const })),
  },
  { id: "hero.pos", label: "Position", depth: 1, keys: k(72, { t: 104, interp: "linear" }, 140) },
  { id: "light", label: "Torch_02 · Intensity", locked: true, keys: k(0, 120, 132, 192) },
];

/** A baked rig: `bones` groups of 10 channels, a key on every `step`th frame of `length`. */
function rig(bones: number, length: number, step: number): TimelineTrack[] {
  const out: TimelineTrack[] = [];
  const CH = ["loc.x", "loc.y", "loc.z", "rot.w", "rot.x", "rot.y", "rot.z", "scl.x", "scl.y", "scl.z"];
  for (let b = 0; b < bones; b++) {
    out.push({ id: `b${b}`, label: `Bone_${b}`, group: true });
    for (const c of CH) {
      const keys = [];
      for (let t = (b * 3) % step; t <= length; t += step) keys.push({ t });
      out.push({ id: `b${b}.${c}`, label: c, depth: 1, keys });
    }
  }
  return out;
}

export default function TimelineStory() {
  const [tracks, setTracks] = createSignal(TRACKS);
  const [range, setRange] = createSignal<[number, number]>([12, 192]);
  const [markers, setMarkers] = createSignal<TimelineMarker[]>([
    { t: 48, label: "door opens" },
    { t: 120, label: "cut" },
  ]);
  const [tab, setTab] = createSignal("Timeline");
  const [big, setBig] = createSignal(rig(200, 2400, 2));
  return (
    <div class="story-block" style={{ gap: "18px" }}>
      <Row caption="scrub the ruler · drag keys · marquee · dbl-click a lane adds a key · M adds a marker · Ctrl+wheel zooms" align="start">
        <div style={{ width: "900px", height: "380px", display: "flex", "flex-direction": "column", background: "var(--surface-viewport)" }}>
          <div style={{ flex: 1 }} />
          <DockPanel
            height={316}
            tabs={["Timeline", "Console"]}
            value={tab()}
            onTab={setTab}
            onClose={() => {}}
            style={{ "border-top": "1px solid rgba(0,0,0,0.7)" }}
          >
            <Timeline
              tracks={tracks()}
              onChange={setTracks}
              length={240}
              fps={24}
              range={range()}
              onRange={setRange}
              markers={markers()}
              onMarkers={setMarkers}
            />
          </DockPanel>
        </div>
      </Row>
      <Row caption="baked rig · 2 200 tracks · 1.3 M keys · rows outside the view are not mounted, keys are painted" align="start">
        <div style={{ width: "900px" }}>
          <Timeline tracks={big()} onChange={setBig} length={2400} fps={60} height={320} />
        </div>
      </Row>
    </div>
  );
}
