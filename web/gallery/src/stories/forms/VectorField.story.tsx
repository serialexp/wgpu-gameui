import { VectorField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/VectorField"];

export default function VectorFieldStory() {
  const [pos, setPos] = createSignal([12.4, 0, -3.25]);
  const [uv, setUv] = createSignal([0.5, 0.25]);
  return (
    <Fields caption="xyz with label · uv · bare">
      <VectorField label="Position" value={pos()} onChange={setPos} />
      <VectorField label="Tiling" value={uv()} axes={["U", "V"]} onChange={setUv} />
      <VectorField value={pos()} onChange={setPos} />
    </Fields>
  );
}
