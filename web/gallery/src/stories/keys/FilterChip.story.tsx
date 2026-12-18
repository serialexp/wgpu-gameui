import { FilterChip } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { createStore } from "solid-js/store";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/FilterChip"];

export default function FilterChipStory() {
  const [levels, setLevels] = createStore<Record<string, boolean>>({ info: true, warn: true, error: false, verbose: false });
  return (
    <Row caption="filter chips">
      <For each={Object.keys(levels)}>
        {(level) => (
          <FilterChip on={levels[level]} onChange={(on) => setLevels(level, on)}>
            {level}
          </FilterChip>
        )}
      </For>
    </Row>
  );
}
