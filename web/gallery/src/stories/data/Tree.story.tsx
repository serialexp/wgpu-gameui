import { Tree, type TreeNode } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/Tree"];

const SCENE: TreeNode[] = [
  {
    id: "harbour",
    label: "Harbour",
    children: [
      { id: "cam", label: "Main Camera", glyph: "video-camera" },
      {
        id: "lights",
        label: "Lights",
        children: [
          { id: "sun", label: "Sun", glyph: "sun" },
          { id: "lamps", label: "Quay lamps ×14", glyph: "lightbulb" },
        ],
      },
      { id: "crane", label: "Harbour crane", thumb: { name: "Harbour crane" } },
      { id: "baked", label: "Baked navmesh", glyph: "polygon", disabled: true, reason: "Generated — rebake to change" },
    ],
  },
  { id: "water", label: "Water", glyph: "waves" },
];

const BIG: TreeNode[] = [
  {
    id: "debris",
    label: "Debris (9 999)",
    children: Array.from({ length: 9_999 }, (_, i) => ({ id: `d${i}`, label: `chunk_${i}`, glyph: "cube" })),
  },
];

export default function TreeStory() {
  const [sel, setSel] = createSignal("sun");
  const [bigSel, setBigSel] = createSignal<string | undefined>(undefined);
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <div class="story-block" style={{ width: "240px" }}>
        <Caption>outliner · disabled row keeps its tooltip</Caption>
        <Tree nodes={SCENE} selected={sel()} onSelect={setSel} defaultOpen={{ harbour: true, lights: true }} />
      </div>
      <div class="story-block" style={{ width: "240px" }}>
        <Caption>10 000 rows in a 220px scroller · no eye</Caption>
        <div style={{ height: "220px", "overflow-y": "auto" }}>
          <Tree nodes={BIG} selected={bigSel()} onSelect={setBigSel} defaultOpen={{ debris: true }} visibility={false} />
        </div>
      </div>
    </div>
  );
}
