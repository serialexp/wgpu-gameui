import { Banner } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["feedback/Banner"];

export default function BannerStory() {
  return (
    <div class="story-block" style={{ width: "340px", gap: "9px" }}>
      <Caption>info · warn · error</Caption>
      <Banner>Lightmaps are stale. Rebake before exporting this level.</Banner>
      <Banner tone="warn">4 meshes exceed the 64k triangle budget.</Banner>
      <Banner tone="error">
        Shader compile failed:{" "}
        <span style={{ "font-family": "var(--font-mono)", "font-size": "10.5px" }}>water_caustics.wgsl:41</span>
      </Banner>
    </div>
  );
}
