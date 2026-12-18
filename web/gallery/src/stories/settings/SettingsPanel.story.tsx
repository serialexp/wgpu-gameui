import { SettingsPanel } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { demoFs, places } from "../dialogs/demoFs.ts";
import { settingsSchema } from "./schema.tsx";

export const claims = ["settings/SettingsPanel"];

export default function SettingsPanelStory() {
  const schema = settingsSchema();
  const [values, setValues] = createSignal<Record<string, unknown>>({
    "vp.fov": 75,
    "grid.size": 0.5,
    "k.frame": ["Ctrl", "F"],
  });
  return (
    <Row caption="tabs · page nav · typed rows · search spans every tab · path … opens the file dialog over the panel" align="start">
      <SettingsPanel
        schema={schema}
        values={values()}
        onChange={(k, v) => setValues((p) => ({ ...p, [k]: v }))}
        onClose={() => {}}
        file="~/.forge/editor.toml"
        width={664}
        height={484}
        fs={demoFs}
        rootLabel="forge"
        places={places}
      />
    </Row>
  );
}
