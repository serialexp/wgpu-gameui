import { Spinner } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/Spinner"];

export default function SpinnerStory() {
  return (
    <Row caption="16 · 24 · 32px">
      <Spinner />
      <Spinner size={24} />
      <Spinner size={32} />
    </Row>
  );
}
