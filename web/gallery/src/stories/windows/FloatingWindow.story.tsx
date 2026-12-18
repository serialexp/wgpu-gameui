import { Button, Checkbox, FloatingWindow, Slider } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["windows/FloatingWindow"];

export default function FloatingWindowStory() {
  const [front, setFront] = createSignal("bake");
  const [open, setOpen] = createSignal(true);
  const [rough, setRough] = createSignal(0.4);
  const [samples, setSamples] = createSignal(0.5);
  const [ao, setAo] = createSignal(true);
  const z = (id: string) => (front() === id ? 3 : 1);
  return (
    <Row caption="drag by the title · resize from the corner · double-click the title to shade" align="start">
      <div
        style={{
          position: "relative",
          width: "760px",
          height: "420px",
          background: "var(--well-deep)",
          border: "1px solid var(--edge-hard)",
          "border-radius": "var(--radius)",
          overflow: "hidden",
        }}
      >
        {open() ? (
          <FloatingWindow
            title="Bake Lighting"
            x={24}
            y={24}
            width={280}
            active={front() === "bake"}
            onFocus={() => setFront("bake")}
            onClose={() => setOpen(false)}
            meta="est. 42 s"
            footer={
              <>
                <Button onClick={() => setOpen(false)}>Cancel</Button>
                <Button variant="primary">Bake</Button>
              </>
            }
            style={{ zIndex: z("bake") }}
          >
            <Slider label="Samples" value={samples()} onChange={setSamples} />
            <Slider label="Roughness" value={rough()} onChange={setRough} />
            <Checkbox checked={ao()} onChange={setAo} label="Ambient occlusion" />
          </FloatingWindow>
        ) : (
          <div style={{ position: "absolute", left: "24px", top: "24px" }}>
            <Button onClick={() => setOpen(true)}>Reopen</Button>
          </div>
        )}
        <FloatingWindow
          kind="panel"
          title="Layers"
          x={340}
          y={40}
          width={220}
          height={200}
          flush
          active={front() === "layers"}
          onFocus={() => setFront("layers")}
          onDock={() => {}}
          dockGlyph="◨"
          style={{ zIndex: z("layers") }}
        >
          <For each={["Terrain", "Props", "Lights", "Gameplay"]}>
            {(l, i) => (
              <div
                style={{
                  height: "21px",
                  display: "flex",
                  "align-items": "center",
                  padding: "0 9px",
                  "font-size": "var(--text-menu)",
                  color: "var(--ink-title)",
                  background: i() % 2 ? "var(--row-zebra)" : "transparent",
                }}
              >
                {l}
              </div>
            )}
          </For>
        </FloatingWindow>
        <FloatingWindow
          title="Find & Replace"
          x={420}
          y={270}
          width={300}
          defaultCollapsed
          active={front() === "find"}
          onFocus={() => setFront("find")}
          style={{ zIndex: z("find") }}
        >
          <span style={{ "font-size": "11px", color: "var(--ink-dim)" }}>Shaded by default — double-click the title.</span>
        </FloatingWindow>
      </div>
    </Row>
  );
}
