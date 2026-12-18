import { TagInput } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/TagInput"];

export default function TagInputStory() {
  const [tags, setTags] = createSignal(["static", "collider"]);
  const [none, setNone] = createSignal<string[]>([]);
  return (
    <Fields caption="tags · empty">
      <TagInput tags={tags()} onChange={setTags} />
      <TagInput tags={none()} onChange={setNone} placeholder="Add label…" />
    </Fields>
  );
}
