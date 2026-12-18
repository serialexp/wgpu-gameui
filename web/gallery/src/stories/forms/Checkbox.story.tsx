import { Checkbox } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["forms/Checkbox"];

export default function CheckboxStory() {
  const [shadows, setShadows] = createSignal(true);
  const [culling, setCulling] = createSignal(false);
  return (
    <>
      <Row caption="on · mixed · off">
        <Checkbox checked={shadows()} onChange={setShadows} label="Cast shadows" />
        <Checkbox mixed label="Children (mixed)" />
        <Checkbox checked={culling()} onChange={setCulling} label="Occlusion culling" />
      </Row>
      <Row caption="disabled · no label">
        <Checkbox disabled checked label="Locked on" />
        <Checkbox disabled label="Locked off" />
        <Checkbox checked={shadows()} onChange={setShadows} />
      </Row>
    </>
  );
}
