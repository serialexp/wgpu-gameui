import { PropertyRow, Slider } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["inspector/PropertyRow"];

export default function PropertyRowStory() {
  const [x, setX] = createSignal(12.4);
  const [mass, setMass] = createSignal(72);
  const [r, setR] = createSignal(0.42);
  return (
    <Row caption="numeric (scrub the label, step with ▴▾) · mixed · read-only · custom control" align="start">
      <div style={{ width: "220px", display: "flex", "flex-direction": "column", gap: "4px" }}>
        <PropertyRow label="Pos X" value={x()} unit="m" onChange={setX} />
        <PropertyRow label="Mass" value={mass()} unit="kg" step={1} precision={1} onChange={setMass} />
        <PropertyRow label="Rot" value={0} mixed onChange={() => {}} />
        <PropertyRow label="Area" value={18.75} unit="m²" />
        <PropertyRow label="Rough">
          <Slider value={r()} onChange={setR} />
        </PropertyRow>
      </div>
    </Row>
  );
}
