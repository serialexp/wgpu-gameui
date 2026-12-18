import { Breadcrumb } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["layout/Breadcrumb"];

export default function BreadcrumbStory() {
  const [path, setPath] = createSignal(["Level_01", "Props", "Lamp_01", "Mesh"]);
  return (
    <div class="story-block" style={{ width: "360px" }}>
      <Caption>click a crumb to go up</Caption>
      <Breadcrumb
        items={path()}
        onSelect={(_, i) => setPath((p) => (i + 1 < p.length ? p.slice(0, i + 1) : ["Level_01", "Props", "Lamp_01", "Mesh"]))}
      />
    </div>
  );
}
