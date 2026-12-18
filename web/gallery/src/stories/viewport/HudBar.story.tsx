import { HudBar, HudKey, HudSelect, type HudSelectOption, HudSep } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { createStore } from "solid-js/store";
import { GRID, Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/HudBar", "viewport/HudKey", "viewport/HudSelect", "viewport/HudSep"];

const CAMERA: HudSelectOption[] = [
  { value: "persp", label: "Perspective" },
  { value: "ortho", label: "Orthographic" },
];
const SHADING: HudSelectOption[] = [
  { value: "lit", label: "Lit", shortcut: "Alt 1" },
  { value: "unlit", label: "Unlit", shortcut: "Alt 2" },
  { value: "wire", label: "Wireframe", shortcut: "Alt 3" },
  { value: "lightmap", label: "Lightmap density", short: "Density" },
];
const STEPS = ["0.125", "0.25", "0.5", "1", "2"].map((v) => ({ value: v, label: `${v} m` }));
const ANGLES = ["5", "15", "45", "90"].map((v) => ({ value: v, label: `${v}°` }));

export default function HudBarStory() {
  const [camera, setCamera] = createSignal("persp");
  const [shade, setShade] = createSignal("lit");
  const [grid, setGrid] = createSignal(true);
  const [stats, setStats] = createSignal(true);
  const [snap, setSnap] = createSignal(true);
  const [step, setStep] = createSignal("0.5");
  const [angle, setAngle] = createSignal("15");
  const [to, setTo] = createStore({ vertex: true, surface: false });
  const [tool, setTool] = createSignal("move");
  return (
    <Row caption="HUD bars · keys latch, selects open below (or above near the bottom edge), a vertical rail" align="start">
      <div style={stage(640, 260)}>
        <div style={GRID} />
        <div style={{ position: "absolute", left: "12px", top: "12px" }}>
          <HudBar>
            <HudSelect title="Camera" value={camera()} options={CAMERA} onChange={setCamera} />
            <HudSelect title="Shading" value={shade()} options={SHADING} onChange={setShade} />
            <HudSep />
            <HudKey on={grid()} title="Grid · G" onClick={() => setGrid(!grid())}>
              #
            </HudKey>
            <HudKey on={stats()} title="Stats" onClick={() => setStats(!stats())} mono>
              fps
            </HudKey>
          </HudBar>
        </div>
        <div style={{ position: "absolute", right: "12px", top: "12px" }}>
          <HudBar vertical>
            <HudKey on={tool() === "move"} title="Move" onClick={() => setTool("move")}>
              M
            </HudKey>
            <HudKey on={tool() === "rotate"} title="Rotate" onClick={() => setTool("rotate")}>
              R
            </HudKey>
            <HudSep vertical />
            <HudKey on={tool() === "scale"} title="Scale" onClick={() => setTool("scale")}>
              S
            </HudKey>
            <HudKey title="Disabled" disabled>
              ⌀
            </HudKey>
          </HudBar>
        </div>
        <div
          style={{ position: "absolute", left: "0", right: "0", bottom: "12px", display: "flex", "justify-content": "center" }}
        >
          <HudBar>
            <HudKey on={snap()} title="Snap · hold Ctrl to invert" onClick={() => setSnap(!snap())}>
              Snap
            </HudKey>
            <HudSelect up caption="Grid" title="Grid step" value={step()} options={STEPS} onChange={setStep} />
            <HudSep />
            <HudKey on={to.vertex} title="Snap to vertices" onClick={() => setTo("vertex", !to.vertex)}>
              Vertex
            </HudKey>
            <HudKey on={to.surface} title="Snap to surfaces" onClick={() => setTo("surface", !to.surface)}>
              Surface
            </HudKey>
            <HudSep />
            <HudSelect up caption="Angle" title="Rotation step" value={angle()} options={ANGLES} onChange={setAngle} />
          </HudBar>
        </div>
      </div>
    </Row>
  );
}
