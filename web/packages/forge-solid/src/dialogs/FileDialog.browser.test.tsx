// FileDialog at scale in Chromium, where the listing's window follows a real scroller and the grid
// has measured columns. Every assertion is a count or a position (cells mounted, the selection
// inside the viewport, a tile below another), never a duration (docs/design/forge-web.md,
// "Performance").

import { render } from "@solidjs/testing-library";
import { afterEach, beforeAll, describe, expect, test } from "vitest";
import forgeEntry from "../../styles/forge.css?url";
import { OVERSCAN } from "../foundation/virtual.ts";
import { FileDialog, type FileDialogProps, fileGridColumns, GRID_ALL } from "./FileDialog.tsx";
import type { FileEntry } from "./fileKit.tsx";

beforeAll(async () => {
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = forgeEntry;
  const loaded = new Promise((resolve, reject) => {
    link.onload = resolve;
    link.onerror = reject;
  });
  document.head.append(link);
  await loaded;
});

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const N = 10_000;
const big: FileEntry[] = Array.from({ length: N }, (_, i) => ({
  name: `tile_${String(i).padStart(5, "0")}.lvl`,
  kind: "file",
  size: 1000 + i,
  modified: 0,
}));

function mount(props: Partial<FileDialogProps>) {
  const r = render(() => (
    <div style={{ position: "relative", width: "900px", height: "560px" }}>
      <FileDialog inline fs={() => big} {...props} />
    </div>
  ));
  cleanup = r.unmount;
  const rows = r.container.querySelector("[data-fd-rows]") as HTMLElement;
  const list = rows.closest("[tabindex='0']") as HTMLElement;
  // The ScrollArea's scroller: the nearest ancestor that scrolls.
  let scroller = rows.parentElement as HTMLElement;
  while (scroller && getComputedStyle(scroller).overflowY !== "auto" && getComputedStyle(scroller).overflowY !== "scroll")
    scroller = scroller.parentElement as HTMLElement;
  const cells = () => [...rows.querySelectorAll<HTMLElement>("[data-fd-cell]")];
  /** The footer names the selected file in open mode. */
  const footer = () => (r.getByRole("dialog").lastElementChild?.firstElementChild?.textContent ?? "").trim();
  const cellOf = (name: string) =>
    cells().find((c) => (c.getAttribute("title") ?? c.firstElementChild?.lastElementChild?.textContent) === name);
  const inView = (el: HTMLElement | undefined) => {
    if (!el) return false;
    const a = el.getBoundingClientRect();
    const b = scroller.getBoundingClientRect();
    return a.top >= b.top - 0.5 && a.bottom <= b.bottom + 0.5;
  };
  return { r, rows, list, scroller, cells, footer, cellOf, inView };
}

const key = (el: Element, k: string) =>
  el.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true }));
const nextFrame = () => new Promise((r) => requestAnimationFrame(() => r(null)));
/** Rows a viewport of `view` px plus the overscan each side can mount, with a partial row each end. */
const bound = (view: number, rowH: number) => Math.ceil((view + 2 * OVERSCAN) / rowH) + 2;

describe("FileDialog over 10 000 entries", () => {
  test("the list mounts its window; type-ahead and the arrows keep the selection in view", async () => {
    const t = mount({ autoFocus: true });
    await nextFrame();
    const view = t.scroller.clientHeight;
    expect(view).toBeGreaterThan(100);
    expect(t.cells().length).toBeLessThanOrEqual(bound(view, 22));
    expect(t.cells().length).toBeGreaterThanOrEqual(Math.floor(view / 22));
    // Spacers keep the full height scrollable.
    expect(t.scroller.scrollHeight).toBeGreaterThanOrEqual(N * 22);

    for (const ch of "tile_09000") key(t.list, ch);
    await expect.poll(() => t.footer()).toBe("tile_09000.lvl");
    await expect.poll(() => t.inView(t.cellOf("tile_09000.lvl"))).toBe(true);
    expect(t.cells().length).toBeLessThanOrEqual(bound(view, 22));

    for (let i = 0; i < 40; i++) key(t.list, "ArrowDown");
    await expect.poll(() => t.footer()).toBe("tile_09040.lvl");
    await expect.poll(() => t.inView(t.cellOf("tile_09040.lvl"))).toBe(true);
    for (let i = 0; i < 60; i++) key(t.list, "ArrowUp");
    await expect.poll(() => t.inView(t.cellOf("tile_08980.lvl"))).toBe(true);
    expect(t.cells().length).toBeLessThanOrEqual(bound(view, 22));
  });

  test("a scroll by hand moves the window", async () => {
    const t = mount({ autoFocus: false });
    await nextFrame();
    t.scroller.scrollTop = 5000 * 22;
    t.scroller.dispatchEvent(new Event("scroll"));
    await expect.poll(() => t.cellOf("tile_05000.lvl") != null).toBe(true);
    expect(t.cellOf("tile_00000.lvl")).toBeUndefined();
    expect(t.cells().length).toBeLessThanOrEqual(bound(t.scroller.clientHeight, 22));
  });

  test("the grid mounts rows of its window; ↓ lands on the tile below", async () => {
    const t = mount({ autoFocus: true, initialView: "grid" });
    await nextFrame();
    await nextFrame();
    const cols = fileGridColumns(t.rows.clientWidth);
    expect(cols).toBeGreaterThan(1);
    const tile = t.cells()[0].getBoundingClientRect().height;
    expect(tile).toBeGreaterThan(60);
    const view = t.scroller.clientHeight;
    await expect.poll(() => t.cells().length).toBeLessThanOrEqual(bound(view, tile + 4) * cols);
    // Every tile is one height (two label lines reserved), so the rows' offsets are exact.
    const heights = new Set(t.cells().map((c) => Math.round(c.getBoundingClientRect().height)));
    expect(heights.size).toBe(1);

    for (const ch of "tile_05001") key(t.list, ch);
    await expect.poll(() => t.footer()).toBe("tile_05001.lvl");
    const from = t.cellOf("tile_05001.lvl")?.getBoundingClientRect().left;
    key(t.list, "ArrowDown");
    const below = `tile_${String(5001 + cols).padStart(5, "0")}.lvl`;
    await expect.poll(() => t.footer()).toBe(below);
    await expect.poll(() => t.inView(t.cellOf(below))).toBe(true);
    expect(t.cellOf(below)?.getBoundingClientRect().left).toBeCloseTo(from ?? -1, 0);
    expect(t.cells().length).toBeLessThanOrEqual(bound(view, tile + 4) * cols);
  });

  test(`a grid of ${GRID_ALL} entries mounts them all, as upstream lays it out`, async () => {
    const t = mount({ autoFocus: false, initialView: "grid", fs: () => big.slice(0, GRID_ALL) });
    await nextFrame();
    expect(t.cells().length).toBe(GRID_ALL);
  });

  test("switching views re-windows the same folder", async () => {
    const t = mount({ autoFocus: false });
    await nextFrame();
    const listCount = t.cells().length;
    (t.r.getByTitle("Grid").firstElementChild as HTMLElement).click();
    await nextFrame();
    await nextFrame();
    const cols = fileGridColumns(t.rows.clientWidth);
    expect(t.cells().length).toBeLessThanOrEqual(bound(t.scroller.clientHeight, 60) * cols);
    (t.r.getByTitle("List").firstElementChild as HTMLElement).click();
    await nextFrame();
    expect(t.cells().length).toBeLessThanOrEqual(Math.max(listCount, bound(t.scroller.clientHeight, 22)));
  });
});
