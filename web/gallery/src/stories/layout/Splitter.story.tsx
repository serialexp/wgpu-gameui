import { Splitter } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/Splitter"];

const pane = {
  padding: "8px",
  "font-family": "var(--font-mono)",
  "font-size": "10px",
  color: "var(--ink-muted)",
  background: "rgba(16,19,22,0.85)",
};

export default function SplitterStory() {
  const [w, setW] = createSignal(120);
  const [h, setH] = createSignal(40);
  let box!: HTMLDivElement;
  let col!: HTMLDivElement;
  return (
    <div class="story-block" style={{ width: "360px" }}>
      <Caption>vertical · drag the grip</Caption>
      <div ref={box} style={{ display: "flex", height: "70px", border: "1px solid var(--edge-hard)", "border-radius": "1px" }}>
        <div style={{ ...pane, width: `${w()}px` }}>{w()} px</div>
        <Splitter onDrag={(e) => setW(Math.max(60, Math.min(260, e.clientX - box.getBoundingClientRect().left)))} />
        <div style={{ flex: 1 }} />
      </div>
      <Caption>horizontal</Caption>
      <div
        ref={col}
        style={{ display: "flex", "flex-direction": "column", height: "120px", border: "1px solid var(--edge-hard)" }}
      >
        <div style={{ ...pane, height: `${h()}px`, "box-sizing": "border-box" }}>{h()} px</div>
        <Splitter
          orientation="horizontal"
          onDrag={(e) => setH(Math.max(20, Math.min(100, e.clientY - col.getBoundingClientRect().top)))}
        />
        <div style={{ flex: 1 }} />
      </div>
    </div>
  );
}
