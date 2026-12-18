import { type Setting, SettingRow } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { demoFs, places } from "../dialogs/demoFs.ts";

export const claims = ["settings/SettingRow"];

const ROWS: Setting[] = [
  { key: "toggle", label: "Show Tooltips", description: "Hover a control for 600 ms to see its name.", type: "toggle", default: true },
  { key: "number", label: "Interval", type: "number", unit: "min", min: 1, max: 60, default: 5 },
  { key: "slider", label: "Field of View", type: "slider", min: 30, max: 120, precision: 0, unit: "°", default: 60 },
  { key: "enum", label: "Interface Scale", type: "enum", options: ["90%", "100%", "125%"], default: "100%", restart: true },
  { key: "choice", label: "Units", type: "choice", options: ["m", "cm", "ft"], default: "m" },
  { key: "text", label: "Package Name", type: "text", mono: true, default: "level_01" },
  { key: "path", label: "Backup Folder", type: "path", default: "/exports" },
  { key: "color", label: "Grid Colour", type: "color", default: "#2b3137" },
  { key: "keybind", label: "Frame Selection", type: "keybind", default: ["F"] },
  {
    key: "off",
    label: "Tablet Pressure",
    description: "Needs a connected pen tablet.",
    type: "toggle",
    default: false,
    disabled: true,
    reason: "No tablet detected",
  },
];

export default function SettingRowStory() {
  const [values, setValues] = createSignal<Record<string, unknown>>({ slider: 75, keybind: ["Ctrl", "F"] });
  return (
    <Row caption="every type · changed rows show the dot and ↺ · RESTART tag · disabled with a reason" align="start">
      <div style={{ width: "460px", "padding-left": "12px" }}>
        <For each={ROWS}>
          {(s) => (
            <SettingRow
              setting={s}
              value={values()[s.key]}
              onChange={(k, v) => setValues((p) => ({ ...p, [k]: v }))}
              fs={demoFs}
              rootLabel="forge"
              places={places}
            />
          )}
        </For>
      </div>
    </Row>
  );
}
