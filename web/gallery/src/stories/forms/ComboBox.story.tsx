import { ComboBox } from "@aeolun/forge-solid";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/ComboBox"];

export default function ComboBoxStory() {
  return (
    <Fields caption="type to filter · starting text">
      <ComboBox options={["Brick_Red", "Brick_Wet", "Concrete", { value: "Marble_Hi", disabled: true, reason: "Not baked" }]} placeholder="Material…" />
      <ComboBox options={["Brick_Red", "Brick_Wet", "Concrete"]} value="brick" />
    </Fields>
  );
}
