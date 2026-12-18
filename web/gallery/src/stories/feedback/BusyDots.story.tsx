import { BusyDots, Spinner } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/BusyDots"];

export default function BusyDotsStory() {
  return (
    <Row caption="staggered pulse · beside a spinner">
      <BusyDots />
      <Spinner />
      <span style={{ "font-size": "11.5px", color: "var(--ink-chip)" }}>Baking · 4.2s</span>
    </Row>
  );
}
