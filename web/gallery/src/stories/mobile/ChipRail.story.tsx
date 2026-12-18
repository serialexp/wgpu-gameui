import { ChipRail } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/ChipRail"];

const MODELS = [
  { id: "fable", label: "Fable", swatch: "oklch(0.66 0.11 22)", figure: 12 },
  { id: "opus", label: "Opus", swatch: "oklch(0.66 0.11 75)", figure: 31 },
  { id: "sol", label: "Sol", swatch: "oklch(0.66 0.11 315)", figure: 8 },
  { id: "luna", label: "Luna", swatch: "oklch(0.66 0.11 230)", figure: 4 },
  { id: "haiku", label: "Haiku", swatch: "oklch(0.66 0.11 125)", figure: 19 },
  { id: "deepseek", label: "Deepseek", swatch: "oklch(0.66 0.11 30)", figure: 2 },
];

export default function ChipRailStory() {
  const [multi, setMulti] = createSignal<string[]>([]);
  const [single, setSingle] = createSignal<string | null>("opus");
  return (
    <div class="story-block">
      <Caption>multi · All exclusive · edges fade where it scrolls</Caption>
      <Strip width={320}>
        <div style={{ padding: "8px 0" }}>
          <ChipRail items={MODELS} value={multi()} onChange={setMulti} />
        </div>
      </Strip>
      <Caption>single · no All</Caption>
      <Strip width={320}>
        <div style={{ padding: "8px 0" }}>
          <ChipRail items={MODELS} multi={false} all={false} value={single()} onChange={setSingle} />
        </div>
      </Strip>
    </div>
  );
}
