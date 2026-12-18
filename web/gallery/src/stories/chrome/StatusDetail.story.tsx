import { Key, StatusDetail } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/StatusDetail"];

const FRAMES = [14.1, 13.8, 15.2, 16.0, 14.4, 19.8, 15.1, 14.0, 13.6, 22.4, 15.0, 14.2, 13.9, 14.8, 16.9, 15.5];

export default function StatusDetailStory() {
  return (
    <Row caption="memory · disk · frame times · connection" align="start">
      <StatusDetail
        title="Memory"
        meta="9.4 / 16 GB"
        total={16}
        stack={[
          { label: "Textures", value: 4.1, display: "4.1 GB", hue: 230 },
          { label: "Meshes", value: 2.6, display: "2.6 GB", hue: 150 },
          { label: "Audio", value: 0.9, display: "0.9 GB", hue: 40 },
          { label: "Other", value: 1.8, display: "1.8 GB", hue: 300 },
        ]}
        footer={<Key pad="2px 8px" fontSize={10}>Purge caches</Key>}
      />
      <StatusDetail
        title="Disk"
        rows={[
          { label: "/", value: "71%", meter: 0.71 },
          { label: "/projects", value: "92%", meter: 0.92, tone: "warn" },
          { label: "/scratch", value: "full", meter: 1, tone: "error" },
          { label: "/mnt/archive", value: "offline", dim: true },
        ]}
      />
      <StatusDetail title="Frame time" meta="60 fps" spark={FRAMES} budget={16.7} sparkUnit=" ms" />
      <StatusDetail
        title="Connection"
        rows={[
          { label: "host", value: "forge.local:7788", selectable: true },
          { label: "latency", value: "4 ms", tone: "ok" },
        ]}
      />
    </Row>
  );
}
