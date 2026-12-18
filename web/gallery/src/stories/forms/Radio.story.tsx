import { Radio } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["forms/Radio"];

const SPACES = [
  { value: "world", label: "World space" },
  { value: "local", label: "Local space" },
  { value: "parent", label: "Parent space" },
];

export default function RadioStory() {
  const [space, setSpace] = createSignal("world");
  const [snap, setSnap] = createSignal("grid");
  return (
    <Row caption="column · row" align="start">
      <Radio value={space()} onChange={setSpace} options={SPACES} />
      <Radio
        direction="row"
        value={snap()}
        onChange={setSnap}
        options={[
          { value: "grid", label: "Grid" },
          { value: "vertex", label: "Vertex" },
          { value: "off", label: "Off" },
        ]}
      />
    </Row>
  );
}
