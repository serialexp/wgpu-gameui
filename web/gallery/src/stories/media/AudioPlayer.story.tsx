import { AudioPlayer } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["media/AudioPlayer"];

/** An Ogg header and nothing after it: the element fails to decode it, with no request. */
const BROKEN = "data:audio/ogg;base64,T2dnUwACAAAAAAAAAAA=";

export default function AudioPlayerStory() {
  return (
    <>
      <Row caption="a real <audio> (a 6 s tone from the gallery's public/media)" align="start">
        <div style={{ width: "420px" }}>
          <AudioPlayer src="media/tone.ogg" title="Test tone" meta="Opus · 22 kHz" loop />
        </div>
      </Row>
      <Row caption="simulated (no src): a three-minute clip, with its download running ahead" align="start">
        <div style={{ width: "420px" }}>
          <AudioPlayer duration={186} title="Ambience — Harbour at dusk" meta="OGG · 2.9 MB" />
        </div>
      </Row>
      <Row caption="compact, for list rows · compact without volume · a file that won't play" align="start">
        <div style={{ width: "320px" }}>
          <AudioPlayer duration={42} compact />
        </div>
        <div style={{ width: "220px" }}>
          <AudioPlayer duration={9} compact volume={false} />
        </div>
        <div style={{ width: "320px" }}>
          <AudioPlayer src={BROKEN} title="broken.ogg" />
        </div>
      </Row>
    </>
  );
}
