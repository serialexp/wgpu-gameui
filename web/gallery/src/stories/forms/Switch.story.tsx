import { Switch } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["forms/Switch"];

export default function SwitchStory() {
  const [a, setA] = createSignal(true);
  const [b, setB] = createSignal(false);
  return (
    <Row caption="on · off">
      <Switch on={a()} onChange={setA} />
      <Switch on={b()} onChange={setB} />
    </Row>
  );
}
