import { Scrubber } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["media/Scrubber"];

const percent = (v: number) => `${Math.round(v * 100)}%`;

export default function ScrubberStory() {
  const [t, setT] = createSignal(74);
  const [vol, setVol] = createSignal(0.7);
  const [scrubbing, setScrubbing] = createSignal(false);
  return (
    <>
      <Row caption="seek bar: drag, hover for the time, ←/→ 5 s (⇧ ×6), Home/End" align="start">
        <div style={{ width: "320px", display: "flex" }}>
          <Scrubber value={t()} max={213} buffered={140} onSeek={setT} onScrub={setScrubbing} />
        </div>
        <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
          {scrubbing() ? "scrubbing" : "idle"}
        </span>
      </Row>
      <Row caption="volume bar · bare meter · disabled">
        <div style={{ width: "80px", display: "flex" }}>
          <Scrubber value={vol()} max={1} step={0.05} onSeek={setVol} format={percent} label="Volume" />
        </div>
        <div style={{ width: "120px", display: "flex" }}>
          <Scrubber value={0.4} max={1} knob={false} tip={false} label="Progress" />
        </div>
        <div style={{ width: "120px", display: "flex" }}>
          <Scrubber value={30} max={100} buffered={60} disabled />
        </div>
      </Row>
    </>
  );
}
