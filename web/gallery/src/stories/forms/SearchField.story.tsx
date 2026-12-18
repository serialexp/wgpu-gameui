import { SearchField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Fields } from "../../storyKit.tsx";

export const claims = ["forms/SearchField"];

const SCOPES = [
  { id: "projects", label: "Projects", hint: "⌘1" },
  { id: "disk", label: "Disk", hint: "⌘2" },
  { id: "web", label: "Web", disabled: true },
];

export default function SearchFieldStory() {
  const [q, setQ] = createSignal("brick");
  const [empty, setEmpty] = createSignal("");
  const [scoped, setScoped] = createSignal("");
  const [scope, setScope] = createSignal("projects");
  return (
    <Fields caption="with text · empty · scoped">
      <SearchField value={q()} onChange={setQ} placeholder="Filter assets" />
      <SearchField value={empty()} onChange={setEmpty} />
      <SearchField value={scoped()} onChange={setScoped} scopes={SCOPES} scope={scope()} onScope={setScope} />
    </Fields>
  );
}
