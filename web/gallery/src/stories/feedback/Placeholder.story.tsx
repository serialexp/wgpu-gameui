import { Placeholder } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/Placeholder"];

export default function PlaceholderStory() {
  return (
    <>
      <Row caption="image · 16:9 · fixed height · round · no caption" align="start">
        <Placeholder width={200} label="Preview · 320×180" />
        <Placeholder width={120} height={90} />
        <Placeholder width={56} height={56} round label="" />
      </Row>
      <Row caption="text" align="start">
        <Placeholder kind="text" width={200} label="Description" />
        <Placeholder kind="text" width={200} lines={5} />
      </Row>
    </>
  );
}
