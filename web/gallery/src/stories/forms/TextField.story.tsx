import { TextField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/TextField"];

export default function TextFieldStory() {
  const [name, setName] = createSignal("Bridge_A");
  return (
    <Fields caption="value · error · mono · placeholder · disabled">
      <TextField label="Name" value={name()} onChange={setName} />
      <TextField label="Invalid" value="Bridge_A" error="Name must be unique in scene" />
      <TextField label="Hash" defaultValue="9f8bb3f" mono />
      <TextField label="Tag" placeholder="Untagged" />
      <TextField label="Locked" value="read only" disabled />
    </Fields>
  );
}
