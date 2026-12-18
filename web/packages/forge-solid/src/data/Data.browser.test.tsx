// The Data group's scale behaviour in Chromium, where windows follow a real scroller and charts
// have a width. Every assertion is a count (rows mounted, path commands, attribute writes,
// elements per mode), never a duration (docs/design/forge-web.md, "Performance").

import { render } from "@solidjs/testing-library";
import { createSignal, type JSX } from "solid-js";
import { afterEach, beforeAll, describe, expect, test, vi } from "vitest";
import forgeEntry from "../../styles/forge.css?url";
import type { VirtualHandle } from "../foundation/virtual.ts";
import { AssetGrid } from "./AssetGrid.tsx";
import { BAR_CANVAS_AT, type Bar, BarChart } from "./BarChart.tsx";
import { DragList } from "./DragList.tsx";
import { LineChart } from "./LineChart.tsx";
import { ListView } from "./ListView.tsx";
import { SCATTER_CANVAS_AT, ScatterPlot } from "./ScatterPlot.tsx";
import { Table } from "./Table.tsx";
import { Tree } from "./Tree.tsx";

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
const VIEW = 300;
/** Rows a window of VIEW px plus 240 px of overscan each side can mount, with one partial row each end. */
const bound = (rowH: number) => Math.ceil((VIEW + 2 * 240) / rowH) + 2;

function mount(ui: () => JSX.Element) {
  const result = render(ui);
  cleanup = result.unmount;
  return result;
}

/** A fixed-height scroller, as an app panel would give the list. */
function Scroller(props: { children: JSX.Element; ref?: (el: HTMLDivElement) => void }) {
  return (
    <div ref={props.ref} data-test-scroller="" style={{ height: `${VIEW}px`, width: "480px", "overflow-y": "auto" }}>
      {props.children}
    </div>
  );
}

const nextFrame = () => new Promise((r) => requestAnimationFrame(() => r(null)));

/** Pixels a canvas has painted (any alpha). */
function painted(canvas: HTMLCanvasElement): number {
  const ctx = canvas.getContext("2d") as CanvasRenderingContext2D;
  const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
  let n = 0;
  for (let i = 3; i < data.length; i += 4) if (data[i]) n++;
  return n;
}

describe("virtualised lists in a real scroller", () => {
  test("ListView mounts a window, scrolls to an index and keys past the window", async () => {
    const items = Array.from({ length: N }, (_, i) => ({ id: `i${i}`, label: `Item ${i}` }));
    const [sel, setSel] = createSignal<string | undefined>("i8999");
    let handle: VirtualHandle | undefined;
    const r = mount(() => (
      <div style={{ height: `${VIEW}px`, width: "480px", display: "flex", "flex-direction": "column" }}>
        <ListView items={items} selected={sel()} onSelect={setSel} ref={(h) => (handle = h)} />
      </div>
    ));
    await expect.poll(() => r.getAllByRole("option").length).toBeLessThanOrEqual(bound(22));
    expect(r.queryByText("Item 9000")).toBeNull();
    handle?.scrollToIndex(9000);
    await expect.poll(() => r.queryByText("Item 9000")).not.toBeNull();
    expect(r.getAllByRole("option").length).toBeLessThanOrEqual(bound(22));
    // The row is fully in view of the list's own scroller.
    const scroller = r.container.querySelector("[data-lv-scroll]")?.parentElement as HTMLElement;
    const row = (r.getByText("Item 9000").closest("[role=option]") as HTMLElement).getBoundingClientRect();
    const box = scroller.getBoundingClientRect();
    expect(row.top).toBeGreaterThanOrEqual(box.top - 0.5);
    expect(row.bottom).toBeLessThanOrEqual(box.bottom + 0.5);
    // Arrow keys move the selection beyond the mounted rows and bring it into view.
    const lb = r.getByRole("listbox");
    for (let i = 0; i < 40; i++) lb.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }));
    expect(sel()).toBe("i9039");
    await expect.poll(() => r.queryByText("Item 9039")).not.toBeNull();
    const opt = r.getByText("Item 9039").closest("[role=option]") as HTMLElement;
    expect(opt.getAttribute("aria-posinset")).toBe("9040");
    expect(opt.getBoundingClientRect().bottom).toBeLessThanOrEqual(scroller.getBoundingClientRect().bottom + 0.5);
  });

  test("Tree mounts a window of its open rows and follows its scroller", async () => {
    const nodes = [
      { id: "root", label: "Root", children: Array.from({ length: N - 1 }, (_, i) => ({ id: `n${i}`, label: `Node ${i}` })) },
    ];
    let sc: HTMLDivElement | undefined;
    let handle: VirtualHandle | undefined;
    const r = mount(() => (
      <Scroller ref={(el) => (sc = el)}>
        <Tree nodes={nodes} defaultOpen={{ root: true }} ref={(h) => (handle = h)} />
      </Scroller>
    ));
    await expect.poll(() => r.getAllByRole("treeitem").length).toBeLessThanOrEqual(bound(20));
    const rowH = r.getAllByRole("treeitem")[0].getBoundingClientRect().height;
    expect(rowH).toBeGreaterThan(0);
    // The spacers keep the full height.
    expect((sc as HTMLDivElement).scrollHeight).toBeCloseTo(N * rowH, -1);
    (sc as HTMLDivElement).scrollTop = (sc as HTMLDivElement).scrollHeight;
    await expect.poll(() => r.queryByText("Node 9998")).not.toBeNull();
    expect(r.getAllByRole("treeitem").length).toBeLessThanOrEqual(bound(rowH));
    handle?.scrollToIndex(1);
    await expect.poll(() => r.queryByText("Node 0")).not.toBeNull();
    expect((sc as HTMLDivElement).scrollTop).toBeLessThanOrEqual(rowH * 2);
  });

  test("Table mounts a window of body rows and scrolls to an index", async () => {
    const rows = Array.from({ length: N }, (_, i) => ({ id: `r${i}`, name: `row ${i}`, size: i }));
    let handle: VirtualHandle | undefined;
    const r = mount(() => (
      <Scroller>
        <Table
          columns={[
            { id: "name", label: "Name" },
            { id: "size", label: "Size" },
          ]}
          rows={rows}
          ref={(h) => (handle = h)}
        />
      </Scroller>
    ));
    await expect.poll(() => r.getAllByRole("row").length - 1).toBeLessThanOrEqual(bound(20));
    handle?.scrollToIndex(7500);
    await expect.poll(() => r.queryByText("row 7500")).not.toBeNull();
    expect(r.getByText("row 7500").closest("[role=row]")?.getAttribute("aria-rowindex")).toBe("7502");
    expect(r.getAllByRole("row").length - 1).toBeLessThanOrEqual(bound(20));
  });

  test("AssetGrid mounts whole grid rows of a window", async () => {
    const items = Array.from({ length: N }, (_, i) => ({ id: `a${i}`, label: `Asset ${i}` }));
    let handle: VirtualHandle | undefined;
    const r = mount(() => (
      <Scroller>
        <AssetGrid items={items} ref={(h) => (handle = h)} />
      </Scroller>
    ));
    await expect.poll(() => r.queryAllByRole("listitem").length).toBeGreaterThan(0);
    const tiles = r.getAllByRole("listitem");
    const tileRect = tiles[0].getBoundingClientRect();
    const cols = tiles.filter((t) => Math.abs(t.getBoundingClientRect().top - tileRect.top) < 1).length;
    expect(cols).toBeGreaterThan(1);
    expect(tiles.length % cols).toBe(0);
    expect(tiles.length / cols).toBeLessThanOrEqual(bound(tileRect.height + 7));
    handle?.scrollToIndex(9999);
    await expect.poll(() => r.queryByText("Asset 9999")).not.toBeNull();
  });

  test("DragList auto-scrolls its scroller while a drag is held at the edge, then drops there", async () => {
    const items = Array.from({ length: N }, (_, i) => ({ id: `d${i}`, label: `Drag ${i}` }));
    const onChange = vi.fn();
    let sc: HTMLDivElement | undefined;
    const r = mount(() => (
      <Scroller ref={(el) => (sc = el)}>
        <DragList items={items} onChange={onChange} />
      </Scroller>
    ));
    await expect.poll(() => r.getAllByRole("listitem").length).toBeLessThanOrEqual(bound(20));
    const scroller = sc as HTMLDivElement;
    const first = r.getByText("Drag 0").closest("[role=listitem]") as HTMLElement;
    const fr = first.getBoundingClientRect();
    first.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, clientX: fr.left + 10, clientY: fr.top + 5 }));
    const edgeY = scroller.getBoundingClientRect().bottom - 2;
    window.dispatchEvent(new MouseEvent("mousemove", { clientX: fr.left + 10, clientY: edgeY }));
    await expect.poll(() => scroller.scrollTop, { timeout: 5000 }).toBeGreaterThan(400);
    expect(r.container.querySelector("[data-drag-slot]")).not.toBeNull();
    // Rows keep mounting as the list scrolls under the held drag.
    expect(r.getAllByRole("listitem").length).toBeLessThanOrEqual(bound(20));
    window.dispatchEvent(new MouseEvent("mouseup", {}));
    expect(onChange).toHaveBeenCalledTimes(1);
    const next = onChange.mock.calls[0][0] as { id: string }[];
    const landed = next.findIndex((x) => x.id === "d0");
    expect(landed).toBeGreaterThan(20);
    expect(next.length).toBe(N);
    const top = scroller.scrollTop;
    await nextFrame();
    await nextFrame();
    expect(scroller.scrollTop).toBe(top);
  });
});

describe("charts at 10 000 points", () => {
  test("LineChart reduces to pixel columns and hovering never rewrites a path", async () => {
    const values = Array.from({ length: N }, (_, i) => 50 + Math.sin(i / 40) * 40 + ((i * 7919) % 13));
    const onHover = vi.fn();
    const r = mount(() => (
      <div style={{ width: "600px" }}>
        <LineChart series={[{ name: "load", colour: "oklch(0.7 0.1 200)", values, area: true }]} onHover={onHover} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("path").length).toBeGreaterThan(0);
    const paths = [...r.container.querySelectorAll("path")];
    for (const p of paths) {
      const commands = (p.getAttribute("d") ?? "").split(/[MLZ]/).length;
      // Two points per pixel column of a < 600px plot, plus the area's closing corners.
      expect(commands).toBeLessThan(2 * 600 + 8);
    }
    const writes = { d: 0 };
    const mo = new MutationObserver((recs) => {
      for (const m of recs) if (m.attributeName === "d") writes.d++;
    });
    mo.observe(r.container, { attributes: true, subtree: true, childList: true });
    const hit = r.container.querySelector("[data-chart-hit]") as HTMLElement;
    const hr = hit.getBoundingClientRect();
    for (let k = 1; k < 20; k++)
      hit.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: hr.left + (hr.width * k) / 20, clientY: hr.top + 40 }));
    await nextFrame();
    mo.disconnect();
    expect(writes.d).toBe(0);
    expect(r.container.querySelectorAll("path").length).toBe(paths.length);
    expect(onHover).toHaveBeenCalled();
    const last = onHover.mock.calls[onHover.mock.calls.length - 1][0] as number;
    expect(last).toBeGreaterThan(N * 0.85);
    expect(last).toBeLessThan(N);
    // The legend and the tooltip both name the series.
    expect(r.getAllByText("load").length).toBe(2);
  });

  const bars = (n: number): Bar[] =>
    Array.from({ length: n }, (_, i) => ({ label: `b${i}`, segments: [10 + (i % 7), 5 + (i % 3)], current: i === n - 1 }));
  const series = [
    { name: "in", colour: "oklch(0.68 0.1 200)" },
    { name: "out", colour: "oklch(0.68 0.1 80)", estimated: true },
  ];

  test(`BarChart draws elements up to ${BAR_CANVAS_AT} bars and one painted canvas past it`, async () => {
    const few = bars(BAR_CANVAS_AT);
    const dom = mount(() => (
      <div style={{ width: "900px" }}>
        <BarChart bars={few} series={series} />
      </div>
    ));
    await expect.poll(() => dom.container.querySelectorAll("[data-bar]").length).toBe(BAR_CANVAS_AT);
    expect(dom.container.querySelector("canvas")).toBeNull();
    cleanup?.();

    // Built once: an inline call in JSX would rebuild the data on every prop read.
    const many = bars(N);
    const overlay = { values: many.map((_, i) => (i % 50) / 50), max: 1, colour: "oklch(0.8 0.05 300)", label: "share" };
    const onHover = vi.fn();
    const r = mount(() => (
      <div style={{ width: "900px" }}>
        <BarChart bars={many} series={series} onHover={onHover} overlay={overlay} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("canvas").length).toBe(1);
    expect(r.container.querySelectorAll("[data-bar]").length).toBe(0);
    const canvas = r.container.querySelector("canvas") as HTMLCanvasElement;
    await expect.poll(() => painted(canvas)).toBeGreaterThan(canvas.width * 20);
    // The whole chart stays a few dozen elements whatever the bar count.
    expect(r.container.querySelectorAll("*").length).toBeLessThan(150);
    const hit = r.container.querySelector("[data-chart-hit]") as HTMLElement;
    const hr = hit.getBoundingClientRect();
    hit.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: hr.left + hr.width / 2, clientY: hr.top + 50 }));
    await expect.poll(() => onHover.mock.calls.length).toBeGreaterThan(0);
    const i = onHover.mock.calls[0][0] as number;
    expect(Math.abs(i - N / 2)).toBeLessThan(N / 50);
    await expect.poll(() => r.queryByText(`b${i}`)).not.toBeNull();
  });
});

describe("ScatterPlot", () => {
  const pts = (n: number) =>
    Array.from({ length: n }, (_, i) => ({ x: (i % 100) / 99, y: 10 + ((i * 37) % 90), flagged: i % 17 === 0 }));

  test(`draws an element per point up to ${SCATTER_CANVAS_AT}, one canvas past it, and hovers the nearest`, async () => {
    const few = pts(SCATTER_CANVAS_AT);
    const dom = mount(() => (
      <div style={{ width: "400px" }}>
        <ScatterPlot points={few} />
      </div>
    ));
    await expect.poll(() => dom.container.querySelectorAll("[data-point]").length).toBe(SCATTER_CANVAS_AT);
    expect(dom.container.querySelector("canvas")).toBeNull();
    cleanup?.();

    const points = [...pts(N - 1), { x: 0.5, y: 200, tip: "the peak" }];
    const r = mount(() => (
      <div style={{ width: "400px" }}>
        <ScatterPlot points={points} format={(v) => `${v} ms`} />
      </div>
    ));
    await expect.poll(() => r.container.querySelectorAll("canvas").length).toBe(1);
    expect(r.container.querySelectorAll("[data-point]").length).toBe(0);
    const canvas = r.container.querySelector("canvas") as HTMLCanvasElement;
    // Thousands of 5px dots: far more than a stray mark, whatever the device pixel ratio.
    await expect.poll(() => painted(canvas)).toBeGreaterThan(5_000);
    // The peak sits alone at the top-centre of the well: hover just beside it.
    const well = canvas.parentElement as HTMLElement;
    const wr = well.getBoundingClientRect();
    const peakX = wr.left + 8 + 14 + 0.5 * (wr.width - 16 - 28);
    const ymax = Number(r.getByText(/^\d+ ms$/).textContent?.replace(" ms", ""));
    const peakY = wr.top + 110 - 8 - (200 / ymax) * (110 - 16);
    well.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: peakX + 3, clientY: peakY + 3 }));
    await expect.poll(() => r.queryByText("the peak")).not.toBeNull();
    expect(r.getByText("200 ms")).toBeInTheDocument();
    expect(r.container.querySelectorAll("[data-point]").length).toBe(1);
    well.dispatchEvent(new MouseEvent("mouseleave", {}));
    await expect.poll(() => r.queryByText("the peak")).toBeNull();
  });
});
