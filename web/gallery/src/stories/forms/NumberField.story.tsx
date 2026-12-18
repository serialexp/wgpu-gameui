import { NumberField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/NumberField"];

export default function NumberFieldStory() {
  const [scale, setScale] = createSignal(1.25);
  const [mass, setMass] = createSignal(80);
  return (
    <Fields caption="step 0.25 · unit, clamped 0–500">
      <NumberField label="Scale" value={scale()} step={0.25} onChange={setScale} />
      <NumberField label="Mass" value={mass()} step={5} min={0} max={500} precision={0} unit="kg" onChange={setMass} />
    </Fields>
  );
}
