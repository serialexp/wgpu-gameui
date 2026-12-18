import { TransformReadout } from "@aeolun/forge-solid";
import { Row, stage } from "../../storyKit.tsx";

export const claims = ["viewport/TransformReadout"];

const MOVE_X = [2.5, 0, 0];
const ROT = [-37.5];
const UNIFORM = [1.25];
const FREE = [0.4, -1.2, 2];
const PLANE = [1.5, 0, -0.75];

export default function TransformReadoutStory() {
  return (
    <Row caption="Move on X with snap · rotate about Z · uniform scale · free move · XZ plane · typed entry" align="start">
      <div style={stage(860, 200)}>
        <TransformReadout mode="move" axis="x" values={MOVE_X} snap="0.5 m" x={0} y={0} />
        <TransformReadout mode="rotate" axis="z" values={ROT} snap="15°" x={270} y={0} />
        <TransformReadout mode="scale" values={UNIFORM} x={560} y={0} hints={false} />
        <TransformReadout mode="move" values={FREE} x={0} y={96} />
        <TransformReadout mode="move" axis="xz" values={PLANE} x={270} y={96} precision={3} />
        <TransformReadout mode="move" axis="y" typed="-3.5" x={560} y={96} />
      </div>
    </Row>
  );
}
