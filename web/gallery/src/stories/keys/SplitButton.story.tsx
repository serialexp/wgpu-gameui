import { SplitButton } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/SplitButton"];

const METHODS = ["Squash and merge", "Rebase and merge", "Create a merge commit"];

export default function SplitButtonStory() {
  const [method, setMethod] = createSignal(METHODS[0]);
  const items = () => METHODS.map((label) => ({ label, radio: label === method() }));
  return (
    <>
      <Row caption="preference · run once">
        <SplitButton variant="primary" menuTitle="merge method" onSelect={setMethod} items={items()}>
          {method()}
        </SplitButton>
        <SplitButton
          menuTitle="export as"
          align="start"
          items={[{ label: "PNG" }, { label: "SVG" }, { label: "PDF", disabled: true, reason: "Bake first" }]}
        >
          Export
        </SplitButton>
      </Row>
      <Row caption="danger · menu disabled · disabled">
        <SplitButton variant="danger" items={[{ label: "Delete all" }]}>
          Delete
        </SplitButton>
        <SplitButton menuDisabled items={[{ label: "PNG" }]}>
          Export
        </SplitButton>
        <SplitButton disabled items={[{ label: "PNG" }]}>
          Export
        </SplitButton>
      </Row>
    </>
  );
}
