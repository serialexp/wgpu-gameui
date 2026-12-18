// SettingsPanel windows its pages and search results over rows of differing heights, measured as
// they mount, and keeps the row holding focus mounted while it is scrolled away: real layout and
// scrolling, so Chromium.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test } from "vitest";
import { OVERSCAN } from "../foundation/virtual.ts";
import { bigSchema } from "./bigSchema.test-util.ts";
import { SettingsPanel } from "./SettingsPanel.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const HEIGHT = 460;

function mount(total: number) {
  const [values, setValues] = createSignal<Record<string, unknown>>({});
  const result = render(() => (
    <SettingsPanel
      schema={bigSchema(total)}
      values={values()}
      onChange={(k, v) => setValues((x) => ({ ...x, [k]: v }))}
      height={HEIGHT}
    />
  ));
  cleanup = result.unmount;
  const c = result.container;
  const search = (q: string) => fireEvent.input(c.querySelector("input") as HTMLInputElement, { target: { value: q } });
  const box = () => c.querySelector("[data-setting-item]")?.parentElement as HTMLElement;
  const pane = () => box().parentElement as HTMLElement;
  const mounted = () => c.querySelectorAll("[data-setting-item]").length;
  return { c, values, search, box, pane, mounted };
}

// The pane is under HEIGHT tall; the window adds OVERSCAN on each side; the shortest row (a header)
// is 38px.
const BOUND = Math.ceil((HEIGHT + 2 * OVERSCAN) / 38) + 2;

describe("SettingsPanel at scale", () => {
  for (const total of [2000, 10000]) {
    test(`matching all ${total} settings mounts a bounded window at every scroll position`, async () => {
      const p = mount(total);
      p.search("setting");
      await expect.poll(() => p.mounted()).toBeGreaterThan(5);
      let max = p.mounted();
      const pane = p.pane();
      // The full height is kept: rows are 38–70px, so total rows × ~38px at least.
      expect(pane.scrollHeight).toBeGreaterThan(total * 38);
      for (const f of [0.25, 0.5, 0.75, 1]) {
        pane.scrollTop = f * (pane.scrollHeight - pane.clientHeight);
        pane.dispatchEvent(new Event("scroll"));
        await new Promise((r) => requestAnimationFrame(() => r(null)));
        max = Math.max(max, p.mounted());
        // What is mounted is what the pane shows: some row's box crosses the pane's middle.
        const mid = pane.getBoundingClientRect().top + pane.clientHeight / 2;
        const rows = [...p.c.querySelectorAll<HTMLElement>("[data-setting-item]")];
        expect(rows.some((r) => r.getBoundingClientRect().top <= mid && r.getBoundingClientRect().bottom >= mid)).toBe(true);
      }
      expect(max).toBeLessThanOrEqual(BOUND);
      // Rows taller than their estimate push the end further down as they are measured; scrolling
      // on to the end reaches the last setting.
      await expect
        .poll(() => {
          pane.scrollTop = pane.scrollHeight;
          pane.dispatchEvent(new Event("scroll"));
          return p.c.querySelector(`[data-setting-item$="/s${total - 1}"]`);
        })
        .not.toBeNull();
      expect(p.mounted()).toBeLessThanOrEqual(BOUND);
    });
  }

  test("rows are placed by their measured heights: no gaps or overlaps between neighbours", async () => {
    const p = mount(2000);
    p.search("setting");
    const pane = p.pane();
    pane.scrollTop = 20_000;
    pane.dispatchEvent(new Event("scroll"));
    // Measurements settle in a frame or two.
    await expect
      .poll(() => {
        const rows = [...p.c.querySelectorAll<HTMLElement>("[data-setting-item]")].map((r) => r.getBoundingClientRect());
        return rows.every((r, i) => i === 0 || Math.abs(r.top - rows[i - 1].bottom) < 0.5);
      })
      .toBe(true);
  });

  test("the row holding focus stays mounted, and keeps its focus, while it is scrolled away and back", async () => {
    const p = mount(2000);
    p.search("setting");
    await expect.poll(() => p.c.querySelector('[data-setting-item="r:t0/p0/s1"]')).not.toBeNull();
    const el = p.c.querySelector('[data-setting-item="r:t0/p0/s1"]') as HTMLElement;
    const field = el.querySelector("input") as HTMLInputElement;
    field.focus();
    const pane = p.pane();
    await expect
      .poll(() => {
        pane.scrollTop = pane.scrollHeight;
        pane.dispatchEvent(new Event("scroll"));
        return p.c.querySelector(`[data-setting-item$="/s1999"]`);
      })
      .not.toBeNull();
    // Still the same element, still focused, still within one row of the window.
    expect(field.isConnected).toBe(true);
    expect(document.activeElement).toBe(field);
    expect(p.mounted()).toBeLessThanOrEqual(BOUND + 1);
    fireEvent.input(field, { target: { value: "kept" } });
    expect(p.values().s1).toBe("kept");
    // Back to the top: it rejoins the window as the same element.
    pane.scrollTop = 0;
    pane.dispatchEvent(new Event("scroll"));
    await expect.poll(() => p.c.querySelector("[data-setting-item$='/s1999']")).toBeNull();
    expect(p.c.querySelector('[data-setting-item="r:t0/p0/s1"]')).toBe(el);
    expect(document.activeElement).toBe(field);
    // Blurring lets it go once it is out of view.
    await expect
      .poll(() => {
        pane.scrollTop = pane.scrollHeight;
        pane.dispatchEvent(new Event("scroll"));
        return p.c.querySelector(`[data-setting-item$="/s1999"]`);
      })
      .not.toBeNull();
    field.blur();
    await expect.poll(() => el.isConnected).toBe(false);
  });
});
