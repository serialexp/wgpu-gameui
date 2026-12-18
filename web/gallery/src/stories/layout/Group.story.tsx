import { Group } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/Group"];

const note = { "font-size": "11px", color: "var(--ink-muted)" };

export default function GroupStory() {
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>open with summary · closed</Caption>
      <Group title="Physics" summary="2">
        <span style={note}>Mass 72.0 · Friction 0.40</span>
      </Group>
      <Group title="Collision" summary="box" defaultOpen={false}>
        <span style={note}>Half extents 0.3 × 0.9 × 0.3</span>
      </Group>
    </div>
  );
}
