// FilterChip in a real flex row: needs layout, so Chromium.

import { render } from "@solidjs/testing-library";
import { For } from "solid-js";
import { afterEach, expect, test } from "vitest";
import { FilterChip } from "./FilterChip.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

test("chips in a row narrower than they are keep their width and scroll instead of overlapping", () => {
  const labels = ["Fable 12", "Opus 31", "Sol 8", "Luna 4", "Haiku 19", "Deepseek 2"];
  const r = render(() => (
    <div
      data-row=""
      style={{ "--hit-min": "44px", display: "flex", gap: "4px", width: "160px", "overflow-x": "auto" } as never}
    >
      <For each={labels}>{(l) => <FilterChip>{l}</FilterChip>}</For>
    </div>
  ));
  cleanup = r.unmount;
  const row = r.container.querySelector("[data-row]") as HTMLElement;
  const chips = [...row.children] as HTMLElement[];
  expect(chips).toHaveLength(labels.length);
  // The drawn pills (the inner spans) sit side by side: no pill runs into the next one.
  const pills = chips.map((c) => (c.firstElementChild as HTMLElement).getBoundingClientRect());
  for (let i = 1; i < pills.length; i++) {
    expect(pills[i].left).toBeGreaterThanOrEqual(pills[i - 1].right);
  }
  // And each tap target holds its pill.
  chips.forEach((c, i) => {
    expect(c.getBoundingClientRect().width).toBeGreaterThanOrEqual(pills[i].width);
  });
  expect(row.scrollWidth).toBeGreaterThan(row.clientWidth);
});
