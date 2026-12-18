import { Button } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/Button"];

export default function ButtonStory() {
  return (
    <>
      <Row caption="variants">
        <Button variant="primary">Primary</Button>
        <Button>Default</Button>
        <Button variant="danger">Delete</Button>
        <Button variant="ghost">Ghost</Button>
      </Row>
      <Row caption="disabled · icon">
        <Button disabled>Disabled</Button>
        <Button icon="⎘">Duplicate</Button>
        <Button icon="floppy-disk" variant="primary">
          Save
        </Button>
      </Row>
      <Row caption="flex">
        <div style={{ display: "flex", gap: "6px", width: "260px" }}>
          <Button flex>Cancel</Button>
          <Button flex variant="primary">
            Apply
          </Button>
        </div>
      </Row>
    </>
  );
}
