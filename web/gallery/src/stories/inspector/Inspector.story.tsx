import {
  Checkbox,
  FileField,
  Inspector,
  PropertyGroup,
  PropertyRow,
  SegmentedTabs,
  Slider,
} from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["inspector/Inspector"];

const BASE = { x: 12.4, y: 0, z: -3.25, mass: 72, rough: 0.42, cast: true };
type Vals = typeof BASE;

export default function InspectorStory() {
  const [sel, setSel] = createSignal<"single" | "multi" | "none">("single");
  const [v, setV] = createSignal<Vals>(BASE);
  const [file, setFile] = createSignal<{ name: string; meta: string } | null>({
    name: "brick_wall_02.ktx2",
    meta: "2048 × 2048 · BC7 · 4.1 MB",
  });
  const dirty = () => JSON.stringify(v()) !== JSON.stringify(BASE);
  const m = () => sel() === "multi";
  const set =
    <K extends keyof Vals>(k: K) =>
    (x: Vals[K]) =>
      setV({ ...v(), [k]: x });
  return (
    <Row caption="scrub a label or step a value — Apply lights and an Edited chip appears; Revert returns" align="start">
      <Inspector
        selection={sel()}
        name="Bridge_A"
        path="Level_01 / Bridge_A"
        dirty={dirty()}
        onApply={() => {}}
        onRevert={() => setV(BASE)}
      >
        <PropertyGroup title="Transform" summary={m() ? "—" : "3"}>
          <PropertyRow label="X" labelWidth={11} value={v().x} mixed={m()} unit="m" onChange={set("x")} />
          <PropertyRow label="Y" labelWidth={11} value={v().y} mixed={m()} unit="m" onChange={set("y")} />
          <PropertyRow label="Z" labelWidth={11} value={v().z} mixed={m()} unit="m" onChange={set("z")} />
        </PropertyGroup>
        <PropertyGroup title="Material" summary={m() ? "—" : "lit · 0.42"}>
          <FileField
            label="Albedo"
            file={file()}
            mixed={m()}
            mixedCount={3}
            onBrowse={() => setFile({ name: "moss_tile_01.ktx2", meta: "1024 × 1024 · BC7 · 1.3 MB" })}
            onClear={() => setFile(null)}
          />
          <PropertyRow label="Rough">
            <Slider value={v().rough} mixed={m()} onChange={set("rough")} />
          </PropertyRow>
          <PropertyRow label="Shadow">
            <Checkbox checked={v().cast} mixed={m()} onChange={set("cast")} label="Cast" />
          </PropertyRow>
        </PropertyGroup>
        <PropertyGroup title="Physics" summary={m() ? "—" : "72 kg"}>
          <PropertyRow label="Mass" value={v().mass} mixed={m()} unit="kg" step={1} precision={1} onChange={set("mass")} />
        </PropertyGroup>
      </Inspector>
      <div style={{ width: "200px", display: "flex", "flex-direction": "column", gap: "8px" }}>
        <SegmentedTabs
          tabs={[
            { id: "single", label: "One" },
            { id: "multi", label: "Three" },
            { id: "none", label: "None" },
          ]}
          value={sel()}
          onChange={(id) => setSel(id as "single" | "multi" | "none")}
        />
      </div>
    </Row>
  );
}
