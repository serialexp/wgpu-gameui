import { VideoPlayer } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["media/VideoPlayer"];

export default function VideoPlayerStory() {
  return (
    <Row
      caption="a real <video> (6 s test card) · simulated over the placeholder; focus a player: Space/K, ←/→, M, F"
      align="start"
    >
      <div style={{ width: "420px" }}>
        <VideoPlayer src="media/clip.webm" title="Test card — 192×108 VP9" />
      </div>
      <div style={{ width: "360px" }}>
        <VideoPlayer duration={95} title="Cutscene 03 (no file)" />
      </div>
    </Row>
  );
}
