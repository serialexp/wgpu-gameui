import { type MediaState, PlayButton } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["media/PlayButton"];

const STATES: MediaState[] = ["paused", "playing", "loading", "ended", "error"];

export default function PlayButtonStory() {
  const [on, setOn] = createSignal(false);
  const toggle = () => setOn(!on());
  return (
    <>
      <Row caption="paused · playing (latched) · loading · ended · error">
        <For each={STATES}>{(s) => <PlayButton state={s} />}</For>
      </Row>
      <Row caption="sizes 18 · 24 · 32, with the progress strip; press to toggle">
        <PlayButton state={on() ? "playing" : "paused"} size={18} progress={0.3} onClick={toggle} />
        <PlayButton state={on() ? "playing" : "paused"} size={24} progress={0.6} onClick={toggle} />
        <PlayButton state={on() ? "playing" : "paused"} size={32} progress={0.9} onClick={toggle} />
      </Row>
    </>
  );
}
