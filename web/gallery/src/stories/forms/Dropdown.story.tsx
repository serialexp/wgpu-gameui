import { Dropdown } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/Dropdown"];

export default function DropdownStory() {
  const [shading, setShading] = createSignal("Standard Lit");
  const [blend, setBlend] = createSignal<string>();
  return (
    <Fields caption="value with a disabled row · placeholder · mixed">
      <Dropdown
        label="Shading"
        options={[
          "Standard Lit",
          "Unlit",
          "Subsurface",
          { value: "Decal", disabled: true, reason: "Needs a projector component" },
        ]}
        value={shading()}
        onChange={setShading}
      />
      <Dropdown
        label="Blend"
        options={["Opaque", "Masked", "Translucent", "Additive", { value: "Modulate", disabled: true }]}
        value={blend()}
        onChange={setBlend}
      />
      <Dropdown label="Shading (mixed)" options={["Standard Lit", "Unlit"]} mixed />
    </Fields>
  );
}
