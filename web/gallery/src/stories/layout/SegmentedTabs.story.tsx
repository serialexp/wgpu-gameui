import { SegmentedTabs } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/SegmentedTabs"];

export default function SegmentedTabsStory() {
  const [tab, setTab] = createSignal("mesh");
  const [mode, setMode] = createSignal("Move");
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>object tabs · string tabs, tight padding</Caption>
      <SegmentedTabs
        tabs={[
          { id: "mesh", label: "Mesh" },
          { id: "mat", label: "Material" },
          { id: "phys", label: "Physics" },
        ]}
        value={tab()}
        onChange={setTab}
      />
      <SegmentedTabs tabs={["Move", "Rotate", "Scale"]} value={mode()} onChange={setMode} tabPadding={4} />
    </div>
  );
}
