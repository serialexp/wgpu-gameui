import { FormField, ListSection, Switch, TextField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/FormField"];

export default function FormFieldStory() {
  const [name, setName] = createSignal("Claude · Fable");
  const [auto, setAuto] = createSignal(true);
  const [hue, setHue] = createSignal("22");
  const bad = () => !/^\d+$/.test(hue()) || Number(hue()) > 360;
  return (
    <Row caption="stacked · inline · readout · error" align="start">
      <Strip>
        <ListSection variant="caption" title="Provider">
          <FormField label="Name" help="Shown in the session list and on the provider row.">
            <TextField value={name()} onChange={setName} />
          </FormField>
          <FormField inline label="Autosave" help="Every minute while a turn runs.">
            <Switch on={auto()} onChange={setAuto} />
          </FormField>
          <FormField
            label="Hue"
            readout={bad() ? undefined : `${hue()}°`}
            error={bad() ? "A whole number from 0 to 360." : undefined}
          >
            <TextField value={hue()} onChange={setHue} invalid={bad()} mono />
          </FormField>
        </ListSection>
      </Strip>
    </Row>
  );
}
