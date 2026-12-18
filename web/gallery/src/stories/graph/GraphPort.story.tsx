import { GraphPort, type GraphPortState, type GraphPortType, PORT_TYPES } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["graph/GraphPort"];

const STATES: GraphPortState[] = ["idle", "hover", "target", "refused", "dim"];
const label = { "font-family": "var(--font-mono)", "font-size": "9px", color: "var(--ink-caption)", width: "52px" } as const;

export default function GraphPortStory() {
  return (
    <div class="story-block" style={{ gap: "16px" }}>
      <Row caption="every type · connected (filled) and open (ring) · exec is an arrowhead · hover the interactive row">
        <div style={{ display: "grid", "grid-template-columns": `60px repeat(${PORT_TYPES.length}, 22px)`, "row-gap": "6px", "align-items": "center" }}>
          <span />
          <For each={PORT_TYPES}>
            {(t) => <span style={{ ...label, width: "auto", "writing-mode": "vertical-rl", transform: "rotate(180deg)" }}>{t}</span>}
          </For>
          <span style={label}>wired</span>
          <For each={PORT_TYPES}>{(t: GraphPortType) => <GraphPort type={t} connected />}</For>
          <span style={label}>open</span>
          <For each={PORT_TYPES}>{(t: GraphPortType) => <GraphPort type={t} />}</For>
          <span style={label}>hover me</span>
          <For each={PORT_TYPES}>{(t: GraphPortType) => <GraphPort type={t} onMouseDown={() => {}} title={t} />}</For>
        </div>
      </Row>
      <Row caption="states while a wire is in hand">
        <div style={{ display: "grid", "grid-template-columns": "60px repeat(3, 22px)", "row-gap": "6px", "align-items": "center" }}>
          <For each={STATES}>
            {(s) => (
              <>
                <span style={label}>{s}</span>
                <GraphPort type="color" state={s} />
                <GraphPort type="color" state={s} connected />
                <GraphPort type="exec" state={s} />
              </>
            )}
          </For>
        </div>
      </Row>
    </div>
  );
}
