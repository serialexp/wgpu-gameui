import { MiniMeter } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Caption, Row } from "../../storyKit.tsx";

export const claims = ["data/MiniMeter"];

export default function MiniMeterStory() {
  return (
    <div class="story-block">
      <Row caption="12% · 50% · 79% · 80% (warn) · 100%">
        <For each={[0.12, 0.5, 0.79, 0.8, 1]}>{(v) => <MiniMeter value={v} />}</For>
      </Row>
      <Caption>warnAt 0.5 · 60px well · no label</Caption>
      <div class="story-row">
        <MiniMeter value={0.62} warnAt={0.5} />
        <MiniMeter value={0.3} width={60} />
        <MiniMeter value={0.3} label={false} />
      </div>
    </div>
  );
}
