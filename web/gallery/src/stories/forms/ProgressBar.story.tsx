import { ProgressBar } from "@aeolun/forge-solid";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/ProgressBar"];

export default function ProgressBarStory() {
  return (
    <Fields caption="determinate · indeterminate · bare">
      <ProgressBar label="Baking lightmap" value={0.62} />
      <ProgressBar label="Compiling shaders" indeterminate />
      <ProgressBar value={0.25} />
    </Fields>
  );
}
