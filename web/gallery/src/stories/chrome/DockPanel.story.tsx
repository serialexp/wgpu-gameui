import { DockPanel, type DockRow } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/DockPanel"];

const ROWS: DockRow[] = [
  { glyph: "▣", label: "Bridge_Main", meta: "mesh" },
  { glyph: "▣", label: "Bridge_A", meta: "mesh" },
  { glyph: "☀", label: "Sun", meta: "light" },
  { glyph: "◎", label: "Camera_01", meta: "camera" },
  { glyph: "▲", label: "rock_02.png", meta: "npot", warn: true },
  { glyph: "{}", label: "spawn.lua", meta: "script", mono: true },
];

export default function DockPanelStory() {
  const [tab, setTab] = createSignal("outliner");
  const big = Array.from({ length: 10_000 }, (_, i) => ({ glyph: "▣", label: `Object_${i}`, meta: "mesh" }));
  return (
    <>
      <Row caption="tabs with counts · rows · header keys" align="start">
        <DockPanel
          tabs={[{ id: "outliner", label: "Outliner", count: ROWS.length }, "Layers", { id: "assets", label: "Assets", count: "1.2k" }]}
          value={tab()}
          onTab={setTab}
          rows={tab() === "outliner" ? ROWS : undefined}
          width={280}
          height={200}
          onMaximize={() => {}}
          onClose={() => {}}
        >
          <div style={{ padding: "10px", color: "var(--ink-dim)", "font-size": "11px" }}>{tab()} panel body</div>
        </DockPanel>
        <DockPanel tabs={["Objects"]} rows={big} width={280} height={200} />
      </Row>
      <Row caption="tab dragging · drop slot · drop target · refused · empty" align="start">
        <DockPanel tabs={["Outliner", "Layers", "Assets"]} value="Layers" draggingTab="Assets" dropSlot={1} width={220} height={120} />
        <DockPanel tabs={["Inspector"]} dropTarget width={220} height={120} />
        <DockPanel tabs={["Inspector"]} dropRefused="Operation windows never dock" width={220} height={120} />
        <DockPanel tabs={[]} width={220} height={120} />
      </Row>
    </>
  );
}
