import { GraphWire, type GraphWireState } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["graph/GraphWire"];

const STATES: GraphWireState[] = ["idle", "hot", "selected", "draft", "refused", "dim"];

export default function GraphWireStory() {
  const [picked, setPicked] = createSignal<string | null>(null);
  return (
    <div class="story-block" style={{ gap: "16px" }}>
      <Row caption="states · float wire">
        <svg width="660" height="70" style={{ background: "var(--graph-bg)", overflow: "visible" }}>
          <For each={STATES}>
            {(s, i) => (
              <>
                <GraphWire id={`s${i()}`} x1={10 + i() * 110} y1={15} x2={90 + i() * 110} y2={55} type="float" state={s} />
                <text x={10 + i() * 110} y={68} fill="var(--ink-caption)" font-size="9" font-family="var(--font-mono)">
                  {s}
                </text>
              </>
            )}
          </For>
        </svg>
      </Row>
      <Row caption="conversion fades colour → vector · exec is thicker · click a wire to pick it">
        <svg width="660" height="80" style={{ background: "var(--graph-bg)", overflow: "visible" }}>
          <GraphWire
            id="conv"
            x1={10}
            y1={20}
            x2={200}
            y2={60}
            type="color"
            toType="vector"
            state={picked() === "conv" ? "selected" : "idle"}
            onMouseDown={() => setPicked("conv")}
          />
          <GraphWire
            id="exec"
            x1={240}
            y1={20}
            x2={430}
            y2={60}
            type="exec"
            state={picked() === "exec" ? "selected" : "idle"}
            onMouseDown={() => setPicked("exec")}
          />
          <GraphWire
            id="tex"
            x1={470}
            y1={60}
            x2={650}
            y2={20}
            type="texture"
            toType="color"
            state={picked() === "tex" ? "selected" : "idle"}
            onMouseDown={() => setPicked("tex")}
          />
        </svg>
      </Row>
    </div>
  );
}
