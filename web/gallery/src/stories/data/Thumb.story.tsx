import { Thumb } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["data/Thumb"];

const FILL = "linear-gradient(135deg, #6a8f3c, #2d4a1e 60%, #1b2a12)";
const SAMPLE =
  "data:image/svg+xml;utf8," +
  encodeURIComponent(
    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'><rect width='8' height='8' fill='#3b6f8f'/><rect x='1' y='4' width='6' height='3' fill='#c9a86a'/><circle cx='5.5' cy='2.2' r='1.2' fill='#f2e6b8'/></svg>",
  );

export default function ThumbStory() {
  return (
    <div class="story-block">
      <For each={[14, 26]}>
        {(size) => (
          <Row caption={`${size}px · image · contain · fill · colour · monogram · glyph · slot · round`}>
            <Thumb size={size} src={SAMPLE} />
            <Thumb size={size} src={SAMPLE} fit="contain" />
            <Thumb size={size} fill={FILL} />
            <Thumb size={size} color="oklch(0.7 0.12 40)" />
            <Thumb size={size} name="Harbour Crane" />
            <Thumb size={size} name="level" />
            <Thumb size={size} glyph="cube" />
            <Thumb size={size} slot />
            <Thumb size={size} name="Ada Lovelace" round />
          </Row>
        )}
      </For>
    </div>
  );
}
