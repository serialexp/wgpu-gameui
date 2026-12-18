import { GradientRamp, type GradientStop } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["editors/GradientRamp"];

export default function GradientRampStory() {
  const [stops, setStops] = createSignal<GradientStop[]>([
    { at: 0, color: "#1b2a4a" },
    { at: 0.45, color: "#d9572b" },
    { at: 0.8, color: "#f3c14b" },
    { at: 1, color: "#fff6dc" },
  ]);
  const [sel, setSel] = createSignal(1);
  return (
    <Row caption="drag a stop along the bar · the selected stop takes the ring" align="start">
      <div style={{ width: "280px" }}>
        <GradientRamp stops={stops()} onChange={setStops} selected={sel()} onSelect={setSel} />
      </div>
      <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
        {`stop ${sel()} · ${stops()[sel()]?.color} @ ${((stops()[sel()]?.at ?? 0) * 100).toFixed(0)}%`}
      </span>
    </Row>
  );
}
