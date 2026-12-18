import { FormField, SaveBar, TextField } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/SaveBar"];

const SAVED = "Claude · Fable";

export default function SaveBarStory() {
  const [saved, setSaved] = createSignal(SAVED);
  const [name, setName] = createSignal(SAVED);
  const [saving, setSaving] = createSignal(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  onCleanup(() => clearTimeout(timer));
  const save = () => {
    setSaving(true);
    timer = setTimeout(() => {
      setSaved(name());
      setSaving(false);
    }, 600);
  };
  return (
    <Row caption="edit the name: the bar docks while dirty · static dirty and saving" align="start">
      <Strip>
        <FormField label="Name">
          <TextField value={name()} onChange={setName} />
        </FormField>
        <SaveBar
          dirty={name() !== saved()}
          message={`1 change to ${saved()}`}
          saving={saving()}
          onRevert={() => setName(saved())}
          onSave={save}
          safeBottom={20}
        />
      </Strip>
      <Strip>
        <SaveBar dirty message="3 changes to Claude · Fable" onRevert={() => {}} onSave={() => {}} />
        <SaveBar dirty saving message="Saving 3 changes" />
      </Strip>
    </Row>
  );
}
