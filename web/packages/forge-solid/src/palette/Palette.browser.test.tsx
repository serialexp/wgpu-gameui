// CommandPalette windows its rows inside its own 308px listbox and scrolls the active row into
// view: both need real layout, so Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import { CommandPalette, type PaletteCommand } from "./CommandPalette.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const many: PaletteCommand[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: `c${i}`,
  label: `Command ${i}`,
  group: `Group ${Math.floor(i / 50)}`,
}));

describe("CommandPalette at 10 000 commands", () => {
  test("keyboard moves keep the active row mounted and in view, while the mounted rows stay bounded", async () => {
    const result = render(() => <CommandPalette commands={many} inline />);
    cleanup = result.unmount;
    const c = result.container;
    const input = c.querySelector("input") as HTMLInputElement;
    const list = c.querySelector('[role="listbox"]') as HTMLElement;
    const activeRow = () => c.querySelector<HTMLElement>('[role="option"][aria-selected="true"]');
    const inView = (el: HTMLElement) => {
      const a = el.getBoundingClientRect();
      const b = list.getBoundingClientRect();
      return a.top >= b.top - 0.5 && a.bottom <= b.bottom + 0.5;
    };
    let maxMounted = 0;
    const mounted = () => c.querySelectorAll('[role="option"]').length;
    for (let i = 0; i < 40; i++) fireEvent.keyDown(input, { key: "PageDown" });
    // 40 × 8 = 320 steps.
    await expect.poll(() => activeRow()?.getAttribute("data-cp-id")).toBe("c320");
    expect(inView(activeRow() as HTMLElement)).toBe(true);
    maxMounted = Math.max(maxMounted, mounted());
    for (let i = 0; i < 25; i++) {
      fireEvent.keyDown(input, { key: "ArrowDown" });
      maxMounted = Math.max(maxMounted, mounted());
    }
    await expect.poll(() => activeRow()?.getAttribute("data-cp-id")).toBe("c345");
    expect(inView(activeRow() as HTMLElement)).toBe(true);
    // Up onto the first command of a group reveals that group's header too.
    for (let i = 0; i < 46; i++) fireEvent.keyDown(input, { key: "ArrowUp" });
    await expect.poll(() => activeRow()?.getAttribute("data-cp-id")).toBe("c299");
    fireEvent.keyDown(input, { key: "ArrowUp" });
    fireEvent.keyDown(input, { key: "ArrowUp" });
    for (let i = 0; i < 47; i++) fireEvent.keyDown(input, { key: "ArrowUp" });
    await expect.poll(() => activeRow()?.getAttribute("data-cp-id")).toBe("c250");
    const head = [...c.querySelectorAll<HTMLElement>("[data-vhead]")].find((h) => h.textContent === "Group 5");
    expect(head && inView(head)).toBe(true);
    expect(maxMounted).toBeLessThan(60);
    // Every row's place is still announced against the whole list.
    expect(activeRow()?.getAttribute("aria-posinset")).toBe("251");
  });

  test("the windowed rows line up with the full list's geometry", () => {
    const result = render(() => <CommandPalette commands={many} inline />);
    cleanup = result.unmount;
    const c = result.container;
    const list = c.querySelector('[role="listbox"]') as HTMLElement;
    list.scrollTop = 50_000;
    list.dispatchEvent(new Event("scroll"));
    const rows = [...c.querySelectorAll<HTMLElement>('[role="option"]')];
    const h = rows[1].getBoundingClientRect().top - rows[0].getBoundingClientRect().top;
    expect(h).toBeGreaterThan(0);
    // The total height is the sum of every row and header, so the scroll range doesn't jump.
    const inner = list.firstElementChild as HTMLElement;
    const heads = 200;
    const headH = (c.querySelector("[data-vhead]") as HTMLElement).getBoundingClientRect().height;
    expect(inner.getBoundingClientRect().height).toBeCloseTo(10_000 * h + heads * headH + (heads - 1) * 4, -1);
  });
});
