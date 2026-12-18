import { type AssetItem, AssetGrid } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/AssetGrid"];

const HUES = [30, 80, 140, 200, 260, 320];
const ASSETS: AssetItem[] = [
  { id: "crane", label: "harbour_crane", icon: "⛭" },
  { id: "lamp", label: "quay_lamp", icon: "✶", fill: "radial-gradient(circle at 30% 30%, #6a5a2c, #241d0c)" },
  { id: "tug", label: "tug_otter", icon: "⛴" },
  { id: "box", label: "container_stack", fill: "linear-gradient(160deg, #8a3b2a, #3a1610)" },
  { id: "bollard", label: "bollard" },
  { id: "rope", label: "mooring_rope", icon: "∿", fill: "radial-gradient(circle at 30% 30%, #5b6b3a, #1d2412)" },
];

const MANY: AssetItem[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: `m${i}`,
  label: `chunk_${i}`,
  fill: `radial-gradient(circle at 30% 30%, oklch(0.5 0.08 ${HUES[i % 6]}), oklch(0.22 0.04 ${HUES[i % 6]}))`,
}));

export default function AssetGridStory() {
  const [sel, setSel] = createSignal("tug");
  const [bigSel, setBigSel] = createSignal<string | undefined>(undefined);
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <div class="story-block" style={{ width: "300px" }}>
        <Caption>click to select</Caption>
        <AssetGrid items={ASSETS} selected={sel()} onSelect={setSel} />
      </div>
      <div class="story-block" style={{ width: "300px" }}>
        <Caption>10 000 assets in a 260px scroller, virtualised by grid row</Caption>
        <div style={{ height: "260px", "overflow-y": "auto" }}>
          <AssetGrid items={MANY} selected={bigSel()} onSelect={setBigSel} min={64} />
        </div>
      </div>
    </div>
  );
}
