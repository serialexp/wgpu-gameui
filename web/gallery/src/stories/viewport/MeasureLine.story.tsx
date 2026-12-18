import { MeasureLine } from "@aeolun/forge-solid";
import { Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/MeasureLine"];

const BOTH: [boolean, boolean] = [true, true];
const START: [boolean, boolean] = [true, false];

export default function MeasureLineStory() {
  return (
    <Row caption="Free ends · one end snapped to a vertex · both snapped · no label">
      <div style={stage(760, 200)}>
        <MeasureLine a={{ x: 30, y: 160 }} b={{ x: 200, y: 40 }} label="6.10 m" />
        <MeasureLine a={{ x: 250, y: 100 }} b={{ x: 450, y: 100 }} label="4.25 m" snapped={START} />
        <MeasureLine a={{ x: 500, y: 40 }} b={{ x: 560, y: 170 }} label="1.38 m" snapped={BOTH} />
        <MeasureLine a={{ x: 620, y: 60 }} b={{ x: 730, y: 150 }} />
      </div>
    </Row>
  );
}
