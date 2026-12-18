import { CurveEditor, type CurvePoint } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["editors/CurveEditor"];

export default function CurveEditorStory() {
  const [pts, setPts] = createSignal<CurvePoint[]>([
    [0, 0.1],
    [0.3, 0.7],
    [0.6, 0.55],
    [1, 0.95],
  ]);
  return (
    <Row caption="drag a key · double-click deletes · click empty space adds" align="start">
      <div style={{ width: "280px" }}>
        <CurveEditor points={pts()} onChange={setPts} />
      </div>
      <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-caption)" }}>
        {`${pts().length} keys`}
      </span>
    </Row>
  );
}
