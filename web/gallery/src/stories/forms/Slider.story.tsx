import { Slider } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/Slider"];

export default function SliderStory() {
  const [r, setR] = createSignal(0.42);
  const [o, setO] = createSignal(0.8);
  return (
    <Fields caption="value · percent format · mixed">
      <Slider label="Roughness" value={r()} onChange={setR} />
      <Slider label="Opacity" value={o()} onChange={setO} format={(v) => `${Math.round(v * 100)}%`} />
      <Slider label="Opacity (mixed)" mixed />
    </Fields>
  );
}
