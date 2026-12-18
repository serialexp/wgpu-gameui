import { Separator } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/Separator"];

export default function SeparatorStory() {
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>rule · labelled · groove · vertical</Caption>
      <Separator />
      <Separator label="Advanced" />
      <Separator variant="groove" />
      <div style={{ display: "flex", height: "28px", gap: "10px", "align-items": "center" }}>
        <span style={{ "font-size": "11px", color: "var(--ink-muted)" }}>Left</span>
        <Separator variant="vertical" />
        <span style={{ "font-size": "11px", color: "var(--ink-muted)" }}>Right</span>
      </div>
    </div>
  );
}
