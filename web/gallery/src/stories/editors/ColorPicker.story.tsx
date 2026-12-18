import { ColorPicker, type Hsv, hsvHex } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["editors/ColorPicker"];

export default function ColorPickerStory() {
  const [hsv, setHsv] = createSignal<Hsv>({ h: 192, s: 0.62, v: 0.72 });
  return (
    <Row caption="drag the plane and the hue strip" align="start">
      <div style={{ width: "220px" }}>
        <ColorPicker value={hsv()} onChange={setHsv} />
      </div>
      <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
        {`h ${hsv().h.toFixed(0)} · s ${hsv().s.toFixed(2)} · v ${hsv().v.toFixed(2)} · ${hsvHex(hsv().h, hsv().s, hsv().v)}`}
      </span>
    </Row>
  );
}
