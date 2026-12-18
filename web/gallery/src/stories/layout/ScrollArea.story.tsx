import { ScrollArea } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["layout/ScrollArea"];

const ROWS = Array.from({ length: 40 }, (_, i) => [`Prop_${String(i + 1).padStart(2, "0")}`, `${(i * 37) % 900}k`]);

function Rows() {
  return (
    <For each={ROWS}>
      {([name, size]) => (
        <div
          style={{
            display: "flex",
            height: "22px",
            "align-items": "center",
            padding: "0 8px",
            "padding-right": "calc(8px + var(--scroll-gutter, 0px))",
            "font-size": "var(--text-menu)",
            color: "var(--ink-muted)",
            "border-bottom": "1px solid rgba(0,0,0,0.25)",
          }}
        >
          <span style={{ flex: 1 }}>{name}</span>
          <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-dim)" }}>{size}</span>
        </div>
      )}
    </For>
  );
}

export default function ScrollAreaStory() {
  return (
    <Row caption="gutter with step keys · overlay · overlay fading" align="start">
      <ScrollArea style={{ width: "200px" }}>
        <Rows />
      </ScrollArea>
      <ScrollArea overlay style={{ width: "200px" }}>
        <Rows />
      </ScrollArea>
      <ScrollArea overlay fade style={{ width: "200px" }}>
        <Rows />
      </ScrollArea>
    </Row>
  );
}
