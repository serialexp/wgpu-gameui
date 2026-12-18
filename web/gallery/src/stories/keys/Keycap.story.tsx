import { Keycap } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/Keycap"];

export default function KeycapStory() {
  return (
    <>
      <Row caption="cap">
        <Keycap keys={["⇧", "Ctrl", "F"]} />
        <Keycap keys={["Esc"]} />
      </Row>
      <Row caption="flat · idle · disabled · tooltip">
        <Keycap variant="flat" keys={["⇧", "Ctrl", "S"]} />
        <Keycap variant="flat" context="disabled" keys={["Ctrl", "Z"]} />
        <Keycap variant="flat" context="tooltip" keys={["F2"]} />
      </Row>
      <Row caption="flat · accent">
        <span style={{ background: "var(--accent)", padding: "3px 8px", "border-radius": "var(--radius)" }}>
          <Keycap variant="flat" context="accent" keys={["Ctrl", "Enter"]} />
        </span>
      </Row>
    </>
  );
}
