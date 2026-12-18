import { Breadcrumb, NodeCanvas, type NodeGraph } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { bigGraph, cardGraph, LIBRARY } from "./demoGraph.tsx";

export const claims = ["graph/NodeCanvas"];

export default function NodeCanvasStory() {
  const [g, setG] = createSignal<NodeGraph>(cardGraph());
  const [sel, setSel] = createSignal<string[]>([]);
  const big = bigGraph(40, 50);
  return (
    <div class="story-block" style={{ gap: "16px" }}>
      <Row caption="drag ports to wire · drag nodes · wheel zoom · Tab or dbl-click adds · dbl-click a wire for a reroute" align="start">
        <div style={{ width: "720px", display: "flex", "flex-direction": "column", gap: "6px" }}>
          <NodeCanvas
            graph={g()}
            onGraphChange={setG}
            selection={sel()}
            onSelectionChange={setSel}
            library={LIBRARY}
            overlay={<Breadcrumb items={["Materials", "Wet stone"]} />}
            style={{ height: "400px" }}
          />
          <span class="story-caption">
            {g().nodes.length} nodes · {g().edges.length} wires · selected {sel().join(", ") || "—"}
          </span>
        </div>
      </Row>
      <Row caption="2 000 nodes · 1 950 wires · only what is in view is mounted" align="start">
        <div style={{ width: "720px" }}>
          <NodeCanvas defaultGraph={big} library={LIBRARY} style={{ height: "360px" }} />
        </div>
      </Row>
    </div>
  );
}
