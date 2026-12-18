import { Button, Tooltip } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/Tooltip"];

// Tooltips draw outside their host, so the rows leave room on the side each one opens to.
export default function TooltipStory() {
  return (
    <>
      <Row caption="pinned · top with shortcut">
        <div style={{ padding: "26px 0 0 70px" }}>
          <Tooltip label="Snap vertices to grid" shortcut="⇧G" pinned>
            <Button>Snap</Button>
          </Tooltip>
        </div>
      </Row>
      <Row caption="hover · bottom · right · left">
        <div style={{ display: "flex", gap: "10px", "padding-bottom": "30px" }}>
          <Tooltip label="Below" side="bottom">
            <Button>Bottom</Button>
          </Tooltip>
          <Tooltip label="To the right" side="right">
            <Button>Right</Button>
          </Tooltip>
          <span style={{ "margin-left": "110px" }}>
            <Tooltip label="To the left" side="left">
              <Button>Left</Button>
            </Tooltip>
          </span>
        </div>
      </Row>
    </>
  );
}
