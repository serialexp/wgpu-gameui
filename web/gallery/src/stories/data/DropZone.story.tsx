import { DropZone } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["data/DropZone"];

export default function DropZoneStory() {
  const [over, setOver] = createSignal(false);
  return (
    <Row caption="idle · active · hover the third to light it">
      <DropZone>Drop a .vox here</DropZone>
      <DropZone active>Release to import</DropZone>
      <div onMouseEnter={() => setOver(true)} onMouseLeave={() => setOver(false)}>
        <DropZone active={over()} width={160}>
          {over() ? "Release to import" : "Hover me"}
        </DropZone>
      </div>
    </Row>
  );
}
