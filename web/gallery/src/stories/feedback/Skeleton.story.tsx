import { Skeleton } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["feedback/Skeleton"];

export default function SkeletonStory() {
  return (
    <div class="story-block" style={{ width: "300px" }}>
      <Caption>default · custom widths</Caption>
      <Skeleton />
      <Skeleton lines={["60%", "95%", "80%", "35%"]} />
    </div>
  );
}
