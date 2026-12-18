import { Button, type GraphNodeTemplate, NodeSearch, type NodeSearchFrom } from "@aeolun/forge-solid";
import { createSignal, Show } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { LIBRARY } from "./demoGraph.tsx";

export const claims = ["graph/NodeSearch"];

const BIG: GraphNodeTemplate[] = Array.from({ length: 3000 }, (_, i) => ({
  ...LIBRARY[i % LIBRARY.length],
  type: `t${i}`,
  title: `${LIBRARY[i % LIBRARY.length].title} ${i}`,
  group: `Group ${Math.floor(i / 100)}`,
}));

const BOX = { position: "relative", width: "320px", height: "360px", background: "var(--graph-bg)", overflow: "hidden" } as const;

function Specimen(props: { caption: string; library: GraphNodeTemplate[]; from?: NodeSearchFrom; threshold?: number }) {
  const [open, setOpen] = createSignal(false);
  const [picked, setPicked] = createSignal("—");
  return (
    <Row caption={props.caption} align="start">
      <div style={BOX}>
        <div style={{ position: "absolute", left: "10px", top: "10px", display: "flex", gap: "8px", "align-items": "center" }}>
          <Button onClick={() => setOpen(true)}>Add node…</Button>
          <span class="story-caption">picked: {picked()}</span>
        </div>
        <Show when={open()}>
          <NodeSearch
            x={40}
            y={50}
            library={props.library}
            from={props.from}
            threshold={props.threshold}
            onPick={(t, p) => {
              setPicked(`${t.title}${p ? ` → ${p}` : ""}`);
              setOpen(false);
            }}
            onClose={() => setOpen(false)}
          />
        </Show>
      </div>
    </Row>
  );
}

export default function NodeSearchStory() {
  return (
    <div class="story-row story-row-start" style={{ gap: "18px", "flex-wrap": "wrap" }}>
      <Specimen caption="whole library, grouped (≤ threshold)" library={LIBRARY} threshold={40} />
      <Specimen caption="searchable · wire in hand gives a float" library={LIBRARY} from={{ side: "out", type: "float" }} threshold={4} />
      <Specimen caption="3 000 templates · windowed" library={BIG} />
    </div>
  );
}
