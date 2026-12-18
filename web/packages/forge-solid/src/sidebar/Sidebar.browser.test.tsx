// DockStack's splitter resizes from measured heights, so it needs real layout: Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import { DockSection } from "./DockSection.tsx";
import { DockStack } from "./DockStack.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("DockStack", () => {
  test("dragging the splitter moves height between its two sections and respects their minimum", () => {
    const result = render(() => (
      <div style={{ height: "406px", display: "flex", "flex-direction": "column" }}>
        <DockStack>
          <DockSection title="A">a</DockSection>
          <DockSection title="B">b</DockSection>
        </DockStack>
      </div>
    ));
    cleanup = result.unmount;
    const [a, b] = [...result.container.querySelectorAll<HTMLElement>("[data-dock-entry]")];
    const splitter = a.nextElementSibling as HTMLElement;
    expect(b.previousElementSibling).toBe(splitter);
    const h = (el: HTMLElement) => el.getBoundingClientRect().height;
    // What the splitter leaves, shared evenly.
    const total = 406 - h(splitter);
    expect(h(a)).toBeCloseTo(total / 2, 0);
    expect(h(b)).toBeCloseTo(total / 2, 0);
    const top = a.getBoundingClientRect().top;
    fireEvent.mouseDown(splitter, { clientY: top + total / 2 + 3 });
    // The pointer sits 3px into the splitter, as upstream's drag assumes.
    fireEvent.mouseMove(window, { clientY: top + 103 });
    expect(h(a)).toBeCloseTo(100, 0);
    expect(h(b)).toBeCloseTo(total - 100, 0);
    // A floors at its header plus 66px.
    fireEvent.mouseMove(window, { clientY: top + 10 });
    expect(h(a)).toBeCloseTo(88, 0);
    fireEvent.mouseUp(window);
    fireEvent.mouseMove(window, { clientY: top + 300 });
    expect(h(a)).toBeCloseTo(88, 0);
  });
});
