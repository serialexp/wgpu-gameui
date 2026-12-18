import { FieldLabel } from "@aeolun/forge-solid";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/FieldLabel"];

export default function FieldLabelStory() {
  return (
    <Fields caption="bare · with readout">
      <FieldLabel>Name</FieldLabel>
      <FieldLabel value="0.42">Roughness</FieldLabel>
    </Fields>
  );
}
