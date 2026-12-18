import { CountBubble } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["data/CountBubble"];

export default function CountBubbleStory() {
  return (
    <Row caption="1 · 12 · 99+">
      <CountBubble count={1} />
      <CountBubble count={12} />
      <CountBubble count="99+" />
    </Row>
  );
}
