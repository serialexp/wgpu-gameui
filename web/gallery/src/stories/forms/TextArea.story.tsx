import { TextArea } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/TextArea"];

export default function TextAreaStory() {
  const [notes, setNotes] = createSignal("Bridge spans the north canal.\nLoad test pending.");
  return (
    <Fields caption="three rows · placeholder">
      <TextArea label="Notes" value={notes()} onChange={setNotes} />
      <TextArea label="Description" placeholder="Describe the asset…" rows={2} />
    </Fields>
  );
}
