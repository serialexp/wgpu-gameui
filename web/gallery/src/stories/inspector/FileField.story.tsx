import { FileField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["inspector/FileField"];

export default function FileFieldStory() {
  const [file, setFile] = createSignal<{ name: string; meta: string } | null>({
    name: "brick_wall_02.ktx2",
    meta: "2048 × 2048 · BC7 · 4.1 MB",
  });
  return (
    <Row caption="linked (× clears) · empty (click the well to browse) · mixed" align="start">
      <div style={{ width: "260px", display: "flex", "flex-direction": "column", gap: "10px" }}>
        <FileField
          label="Albedo"
          file={file()}
          onBrowse={() => setFile({ name: "moss_tile_01.ktx2", meta: "1024 × 1024 · BC7 · 1.3 MB" })}
          onClear={() => setFile(null)}
        />
        <FileField label="Normal" onBrowse={() => {}} />
        <FileField label="Rough" mixed mixedCount={3} onBrowse={() => {}} />
      </div>
    </Row>
  );
}
