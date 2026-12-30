// CommandPalette windows its rows inside its own 308px listbox and scrolls the active row into
// view, and HotkeySheet computes the columns CSS would make: all need real layout, so Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import { hotkeyGroups, paletteCommands } from "../scale.test-util.ts";
import { CommandPalette } from "./CommandPalette.tsx";
import { type HotkeyGroup, HotkeySheet } from "./HotkeySheet.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const many = paletteCommands(10_000);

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

describe("HotkeySheet's columns", () => {
  const rows = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>("[data-hotkey-row]")];
  const groupsOf = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>("[data-hotkey-group]")];
  const frames = async (n: number) => {
    for (let i = 0; i < n; i++) await new Promise((r) => requestAnimationFrame(r));
  };
  const sheet = (groups: HotkeyGroup[], height = 600, width = 900) => {
    const result = render(() => (
      <div style={{ position: "relative", width: `${width}px`, height: `${height}px` }}>
        <HotkeySheet groups={groups} inline />
      </div>
    ));
    cleanup = result.unmount;
    const scroller = groupsOf(result.container)[0].parentElement?.parentElement as HTMLElement;
    return { c: result.container, scroller };
  };
  const words = ["Snap", "Selection", "To", "Nearest", "Grid", "Vertex", "Cross-section", "And", "Keep", "Offset"];
  const label = (seed: number) => Array.from({ length: 1 + (seed % 7) }, (_, i) => words[(seed * 3 + i * 7) % words.length]).join(" ");
  const uneven: HotkeyGroup[] = [3, 9, 1, 6, 12, 2, 7, 4].map((n, g) => ({
    title: `Group ${g}`,
    scope: g % 2 ? "Tools" : undefined,
    items: Array.from({ length: n }, (_, i) => ({
      label: label(g * 13 + i),
      keys: i % 4 === 3 ? undefined : i % 3 ? ["Ctrl", "Shift", String.fromCharCode(65 + g + i)] : ["F"],
    })),
  }));

  for (const width of [900, 560, 300])
    test(`${width} px wide: the groups stand where CSS columns put them`, async () => {
      const { c, scroller } = sheet(uneven, 4000, width);
      await frames(3);
      expect(rows(c).length).toBe(44);
      const css = document.createElement("div");
      css.style.cssText = "column-width: 208px; column-gap: 20px";
      for (const g of groupsOf(c)) {
        const copy = g.cloneNode(true) as HTMLElement;
        copy.style.cssText = "break-inside: avoid";
        css.append(copy);
      }
      const at = (els: HTMLElement[], box: HTMLElement) => {
        const o = box.getBoundingClientRect();
        return els.map((e) => {
          const r = e.getBoundingClientRect();
          return [r.left - o.left, r.top - o.top, r.width, r.height].map((x) => Math.round(x));
        });
      };
      const box = groupsOf(c)[0].parentElement as HTMLElement;
      const ours = at(groupsOf(c), box);
      scroller.append(css);
      expect(ours).toEqual(at([...css.children] as HTMLElement[], css));
      css.remove();
    });

  test("at 2 000 bindings the rows mounted stay bounded, cover the view, and add up", async () => {
    const { c, scroller } = sheet(hotkeyGroups(2000));
    await frames(3);
    const full = scroller.scrollHeight;
    expect(full).toBeGreaterThan(10_000);
    const seen = new Set<string>();
    for (let y = 0; ; y += 300) {
      scroller.scrollTop = y;
      await frames(2);
      expect(rows(c).length).toBeLessThan(200);
      expect(scroller.scrollHeight).toBe(full);
      for (const r of rows(c)) seen.add(r.textContent ?? "");
      const v = scroller.getBoundingClientRect();
      for (const x of [0.17, 0.5]) {
        const hit = document.elementFromPoint(v.left + v.width * x, v.top + v.height / 2);
        if (y + v.height < full) expect(hit?.closest("[data-hotkey-group]")).not.toBeNull();
      }
      if (y > full) break;
    }
    expect(seen.size).toBe(2000);
  });
});
