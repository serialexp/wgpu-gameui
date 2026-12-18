import { Button, FrameGraph } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { BUDGET, capture, FIRST } from "./capture.ts";

export const claims = ["profiler/FrameGraph"];

export default function FrameGraphStory() {
  const cap = capture(240);
  const [range, setRange] = createSignal<[number, number] | undefined>([161, 165]);
  // Live: a 100 000-frame history that grows by one frame per animation frame while running.
  const history: number[] = Array.from({ length: 100_000 }, (_, i) => 12 + Math.sin(i / 40) * 2 + ((i * 7919) % 97) / 30);
  const [live, setLive] = createSignal(history);
  const [running, setRunning] = createSignal(false);
  let raf = 0;
  const tick = () => {
    const h = live();
    const i = h.length;
    setLive([...h.slice(-99_999), 12 + Math.sin(i / 40) * 2 + ((i * 7919) % 97) / 30 + (i % 211 === 0 ? 20 : 0)]);
    raf = requestAnimationFrame(tick);
  };
  const toggle = () => {
    if (running()) cancelAnimationFrame(raf);
    else raf = requestAnimationFrame(tick);
    setRunning(!running());
  };
  onCleanup(() => cancelAnimationFrame(raf));
  return (
    <div class="story-block" style={{ gap: "18px" }}>
      <Row caption="240 frames · drag selects · wheel scrolls history · hitches at 18297, 18403, 18441" align="start">
        <div style={{ width: "720px" }}>
          <FrameGraph frames={cap.durs} budget={BUDGET} firstId={FIRST} range={range()} onRangeChange={setRange} />
        </div>
      </Row>
      <Row caption="100 000-frame history · summary is the visible window · append one frame per animation frame" align="start">
        <div style={{ width: "720px", display: "flex", "flex-direction": "column", gap: "8px" }}>
          <FrameGraph frames={live()} budget={BUDGET} max={30} height={40} />
          <span>
            <Button onClick={toggle}>{running() ? "Stop" : "Run live"}</Button>
          </span>
        </div>
      </Row>
    </div>
  );
}
