import { Icon } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/Icon"];

const NAMES = ["play", "pause", "folder-open", "magnifying-glass", "gear", "eye", "lock", "trash", "cube", "lightning"];

export default function IconStory() {
  return (
    <>
      <For each={["regular", "bold", "fill"] as const}>
        {(weight) => (
          <Row caption={weight}>
            <For each={NAMES}>{(name) => <Icon name={name} weight={weight} title={name} />}</For>
          </Row>
        )}
      </For>
      <Row caption="sizes · colour inherited">
        <Icon name="cube" size={11} weight="bold" />
        <Icon name="cube" />
        <Icon name="cube" size={20} />
        <Icon name="cube" size="2em" />
        <span style={{ color: "var(--accent)" }}>
          <Icon name="lightning" weight="fill" size={20} />
        </span>
      </Row>
    </>
  );
}
