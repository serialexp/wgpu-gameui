import { type DragItem, DragList } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/DragList"];

const LAYERS: DragItem[] = [
  { id: "sky", label: "Sky dome", glyph: "cloud" },
  { id: "terrain", label: "Terrain", glyph: "mountains" },
  { id: "water", label: "Water", glyph: "waves" },
  { id: "props", label: "Props", glyph: "cube" },
  { id: "fx", label: "Effects", glyph: "sparkle" },
];

export default function DragListStory() {
  const [layers, setLayers] = createSignal(LAYERS);
  const [many, setMany] = createSignal<DragItem[]>(
    Array.from({ length: 10_000 }, (_, i) => ({ id: `q${i}`, label: `Queue item ${i}` })),
  );
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <div class="story-block" style={{ width: "220px" }}>
        <Caption>drag a row to reorder</Caption>
        <DragList items={layers()} onChange={setLayers} />
        <span class="story-caption">{layers().map((l) => l.id).join(" · ")}</span>
      </div>
      <div class="story-block" style={{ width: "220px" }}>
        <Caption>10 000 rows · hold a drag at an edge to scroll</Caption>
        <div style={{ height: "220px", "overflow-y": "auto" }}>
          <DragList items={many()} onChange={setMany} />
        </div>
      </div>
    </div>
  );
}
