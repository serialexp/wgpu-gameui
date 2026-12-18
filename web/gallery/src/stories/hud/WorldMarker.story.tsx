import { WorldMarker } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields, Row, stage } from "../../storyKit.tsx";

export const claims = ["hud/WorldMarker"];

const BOUNDS = { width: 520, height: 300 };

export default function WorldMarkerStory() {
  const [mx, setMx] = createSignal(0.7);
  const [log, setLog] = createSignal("—");
  return (
    <>
      <Row caption="On screen: stem to the point · off screen: clamped to the edge with an arrow · hover for the label" align="start">
        <div style={stage(BOUNDS.width, BOUNDS.height)}>
          <WorldMarker
            x={mx() * BOUNDS.width}
            y={150}
            bounds={BOUNDS}
            label="No crop assigned"
            detail="Field 2 · pick a crop"
            icon="plant"
            onClick={() => setLog("pan to Field 2")}
          />
          <WorldMarker x={90} y={230} bounds={BOUNDS} tone="danger" icon="package" label="Stockpile 1 is 92% full" />
          <WorldMarker x={-60} y={60} bounds={BOUNDS} tone="info" icon="user" label="Mira Holt" detail="Idle for 2h" />
          <WorldMarker x={380} y={420} bounds={BOUNDS} tone="ok" icon="check" label="Well finished" />
          <WorldMarker x={300} y={90} bounds={BOUNDS} tone="ok" icon="hammer" size={28} label="Workshop" />
        </div>
      </Row>
      <Fields caption={`Drag past the edge · last click: ${log()}`}>
        <input
          type="range"
          min="0"
          max="1.5"
          step="0.01"
          value={mx()}
          onInput={(e) => setMx(+e.currentTarget.value)}
          style={{ width: "520px", "accent-color": "var(--accent)" }}
        />
      </Fields>
    </>
  );
}
