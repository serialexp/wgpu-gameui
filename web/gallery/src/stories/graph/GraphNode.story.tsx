import { connectedPorts, type GraphNodeData, GraphNode } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { cardGraph } from "./demoGraph.tsx";

export const claims = ["graph/GraphNode"];

const BOX = { position: "relative", width: "700px", height: "260px", background: "var(--graph-bg)", overflow: "hidden" } as const;

export default function GraphNodeStory() {
  const g = cardGraph();
  const [mix, setMix] = createSignal<GraphNodeData>({ ...g.nodes[3], x: 230, y: 20 });
  const [ramp, setRamp] = createSignal<GraphNodeData>({ ...g.nodes[2], x: 20, y: 20 });
  const conn = connectedPorts([{ id: "x", from: { node: "val", port: "v" }, to: { node: "mix", port: "a" } }]);
  const field = (set: typeof setMix) => (pid: string, value: unknown) =>
    set((n) => ({ ...n, inputs: (n.inputs || []).map((p) => (p.id === pid ? { ...p, value } : p)) }));
  return (
    <div class="story-block" style={{ gap: "16px" }}>
      <Row caption="preview well and dropdown · inline fields (slider, colour) · selected primary · collapsed · reroute">
        <div style={BOX}>
          <GraphNode node={ramp()} onFieldChange={field(setRamp)} onToggleCollapse={(c) => setRamp((n) => ({ ...n, collapsed: c }))} />
          <GraphNode
            node={mix()}
            connected={conn}
            selected
            primary
            onFieldChange={field(setMix)}
            onToggleCollapse={(c) => setMix((n) => ({ ...n, collapsed: c }))}
          />
          <GraphNode node={{ ...g.nodes[1], x: 460, y: 20 }} selected />
          <GraphNode node={{ ...g.nodes[0], x: 460, y: 80 }} lifted />
          <GraphNode
            node={{ id: "r1", kind: "reroute", x: 500, y: 200, inputs: [{ id: "in", type: "color" }], outputs: [{ id: "out", type: "color" }] }}
            connected={new Set(["in:r1:in"])}
          />
        </div>
      </Row>
    </div>
  );
}
