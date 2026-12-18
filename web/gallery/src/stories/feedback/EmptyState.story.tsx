import { EmptyState } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["feedback/EmptyState"];

export default function EmptyStateStory() {
  const [made, setMade] = createSignal(0);
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>with action · glyph only</Caption>
      <EmptyState
        height={128}
        title="No entities in selection"
        hint={made() ? `Created ${made()} so far.` : "Select something in the viewport, or"}
        action="Create Entity"
        onAction={() => setMade(made() + 1)}
      />
      <EmptyState height={80} glyph="folder-open" hint="This folder is empty." />
    </div>
  );
}
