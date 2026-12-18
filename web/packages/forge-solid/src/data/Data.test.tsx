// The Data group in jsdom: logic, ARIA and the countable side of the scale work (how many rows a
// 10 000-row list mounts, how many points a hover looks at). Layout-dependent behaviour (windows
// that follow a real scroller, canvas switching, chart hover) is in Data.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { NO_LAYOUT_VIEW, OVERSCAN, rowAt, uniformOffsets } from "../foundation/virtual.ts";
import { AssetGrid, gridColumns } from "./AssetGrid.tsx";
import { type Bar, type Geo, layerBars, layerPoints } from "./BarChart.tsx";
import { niceMax, reduceColumns, timeTicks } from "./chartKit.ts";
import { CountBubble } from "./CountBubble.tsx";
import { DRAG_EDGE, DRAG_SPEED, DragList, dropSlot, edgeStep, moveTo } from "./DragList.tsx";
import { DropZone } from "./DropZone.tsx";
import { type ListItem, ListView } from "./ListView.tsx";
import { MiniMeter } from "./MiniMeter.tsx";
import { createPointGrid } from "./ScatterPlot.tsx";
import { Table, type TableRow } from "./Table.tsx";
import { hueOf, initials, Thumb } from "./Thumb.tsx";
import { Tree, type TreeNode } from "./Tree.tsx";
import { allot, Waffle } from "./Waffle.tsx";

/**
 * Rows of `h` px a window mounts in jsdom: the view plus the overscan below it. ListView's own
 * scroller has no layout, so it assumes NO_LAYOUT_VIEW; the others scroll with the document,
 * whose view is the window.
 */
const noLayoutRows = (h: number, view = window.innerHeight) => Math.floor((view + OVERSCAN) / h) + 1;

describe("virtual helpers", () => {
  test("rowAt finds the row holding y, clamped to the list", () => {
    const o = uniformOffsets(10, 20);
    expect(rowAt(o, -5)).toBe(0);
    expect(rowAt(o, 0)).toBe(0);
    expect(rowAt(o, 19.9)).toBe(0);
    expect(rowAt(o, 20)).toBe(1);
    expect(rowAt(o, 199)).toBe(9);
    expect(rowAt(o, 5000)).toBe(9);
    expect(rowAt(uniformOffsets(0, 20), 10)).toBe(0);
  });
});

describe("Thumb", () => {
  test("resolves src, then fill, then colour, then name, then glyph, then the slot", () => {
    const { container } = render(() => (
      <>
        <Thumb src="a.png" color="red" name="Nope" />
        <Thumb fill="rgb(1, 2, 3)" color="red" />
        <Thumb color="rgb(9, 8, 7)" name="Nope" />
        <Thumb name="hello world" glyph="file" />
        <Thumb name="ignored" slot />
        <Thumb />
      </>
    ));
    const tiles = [...container.children] as HTMLElement[];
    expect(tiles[0].querySelector("img")?.getAttribute("src")).toBe("a.png");
    expect(tiles[1].querySelector("img")).toBeNull();
    expect(tiles[1].style.background).toContain("rgb(1, 2, 3)");
    expect(tiles[2].style.background).toContain("rgb(9, 8, 7)");
    expect(tiles[3].textContent).toBe("HW");
    expect(tiles[4].title).toBe("No image");
    expect(tiles[5].title).toBe("No image");
  });

  test("initials take two words or two characters; tiny tiles show one", () => {
    expect(initials("hello world")).toBe("HW");
    expect(initials("forge")).toBe("FO");
    expect(initials("x")).toBe("X");
    expect(initials("--")).toBe("?");
    expect(initials("my_level-02 final")).toBe("ML");
    const { container } = render(() => <Thumb name="hello world" size={10} />);
    expect(container.textContent).toBe("H");
  });

  test("a name always hashes to the same hue in 0..359", () => {
    expect(hueOf("forge")).toBe(hueOf("forge"));
    expect(hueOf("forge")).not.toBe(hueOf("forgf"));
    for (const s of ["", "a", "a long name with spaces", "日本"]) {
      expect(hueOf(s)).toBeGreaterThanOrEqual(0);
      expect(hueOf(s)).toBeLessThan(360);
    }
  });
});

describe("CountBubble, MiniMeter, DropZone", () => {
  test("CountBubble shows its count", () => {
    const { getByText } = render(() => <CountBubble count={12} />);
    expect(getByText("12").style.borderRadius).toBe("var(--radius-pill)");
  });

  test("MiniMeter clamps to 0..100% and turns amber at warnAt", () => {
    const { getByText } = render(() => (
      <>
        <MiniMeter value={1.5} />
        <MiniMeter value={-1} />
        <MiniMeter value={0.79} />
        <MiniMeter value={0.5} warnAt={0.5} />
      </>
    ));
    expect(getByText("100%").style.color).toBe("var(--warn-meta)");
    expect(getByText("0%").style.color).toBe("var(--ink-glyph)");
    expect(getByText("79%").style.color).toBe("var(--ink-glyph)");
    expect(getByText("50%").style.color).toBe("var(--warn-meta)");
    const fill = getByText("100%").previousElementSibling?.firstElementChild as HTMLElement;
    expect(fill.style.width).toBe("100%");
  });

  test("MiniMeter without a label is only the well", () => {
    const { container } = render(() => <MiniMeter value={0.4} label={false} />);
    expect(container.textContent).toBe("");
  });

  test("DropZone outlines in accent while active", () => {
    const { getByText } = render(() => (
      <>
        <DropZone active>on</DropZone>
        <DropZone>off</DropZone>
      </>
    ));
    expect(getByText("on").getAttribute("style")).toContain("var(--accent-tick)");
    expect(getByText("off").getAttribute("style")).not.toContain("var(--accent-tick)");
  });
});

describe("Waffle", () => {
  const segs = [
    { id: "a", label: "Alpha", value: 1, color: "rgb(255, 0, 0)" },
    { id: "b", label: "Beta", value: 1, color: "rgb(0, 255, 0)" },
    { id: "c", label: "Gamma", value: 1, color: "rgb(0, 0, 255)" },
  ];

  test("allot sums exactly to the filled share, by largest remainder", () => {
    expect(allot(segs, 3, 100)).toEqual([34, 33, 33]);
    expect(allot(segs, 6, 100).reduce((a, b) => a + b, 0)).toBe(50);
    for (const cells of [7, 10, 64, 100, 333]) {
      const counts = allot([{ ...segs[0], value: 13 }, { ...segs[1], value: 29 }, { ...segs[2], value: 58 }], 100, cells);
      expect(counts.reduce((a, b) => a + b, 0)).toBe(cells);
    }
  });

  test("a total above the sum leaves sockets and a Free legend row", () => {
    const { container, getByText } = render(() => <Waffle segments={segs} total={6} cells={10} />);
    const cells = container.firstElementChild?.firstElementChild?.children as HTMLCollectionOf<HTMLElement>;
    expect(cells.length).toBe(10);
    const sockets = [...cells].filter((c) => c.style.background === "var(--socket-fill)");
    expect(sockets.length).toBe(5);
    expect(getByText("Free")).toBeInTheDocument();
    expect(getByText("50%")).toBeInTheDocument();
  });

  test("hovering a legend row dims every other segment's cells", () => {
    const onHover = vi.fn();
    const { container, getByText } = render(() => <Waffle segments={segs} cells={9} columns={3} onHover={onHover} />);
    fireEvent.mouseEnter(getByText("Beta").parentElement as HTMLElement);
    expect(onHover).toHaveBeenLastCalledWith("b");
    const cells = [...(container.firstElementChild?.firstElementChild?.children ?? [])] as HTMLElement[];
    const lit = cells.filter((c) => c.style.opacity === "1");
    expect(lit.length).toBe(3);
    expect(lit.every((c) => c.title === "Beta")).toBe(true);
  });

  test("a controlled hovered id wins over the pointer", () => {
    const { container } = render(() => <Waffle segments={segs} cells={9} hovered="c" />);
    const cells = [...(container.firstElementChild?.firstElementChild?.children ?? [])] as HTMLElement[];
    fireEvent.mouseEnter(cells[0]);
    expect(cells.filter((c) => c.style.opacity === "1").every((c) => c.title === "Gamma")).toBe(true);
  });
});

function listItems(n: number): ListItem[] {
  return Array.from({ length: n }, (_, i) => ({ id: `i${i}`, label: `Item ${i}` }));
}

function mountList(items: ListItem[], extra: { onExpand?: (id: string) => void; onOpen?: (id: string) => void } = {}) {
  const [sel, setSel] = createSignal<string | undefined>(undefined);
  const onSelect = vi.fn((id: string) => setSel(id));
  const result = render(() => (
    <ListView items={items} selected={sel()} onSelect={onSelect} onExpand={extra.onExpand} onOpen={extra.onOpen} />
  ));
  const box = result.getByRole("listbox");
  const key = (k: string) => fireEvent.keyDown(box, { key: k });
  return { result, box, key, sel, setSel, onSelect };
}

describe("ListView", () => {
  const grouped: ListItem[] = [
    { id: "h1", kind: "header", label: "Group one", meta: 3 },
    { id: "a", label: "Alpha" },
    { id: "b", label: "Bravo", disabled: true, reason: "locked" },
    { id: "c", label: "Charlie" },
    { id: "m1", kind: "more", label: "12 older" },
    { id: "h2", kind: "header", label: "Group two", collapsed: true },
    { id: "d", label: "Delta" },
  ];

  test("arrows skip disabled, header and more rows and stop at the ends", () => {
    const { key, sel } = mountList(grouped);
    key("ArrowDown");
    expect(sel()).toBe("a");
    key("ArrowDown");
    expect(sel()).toBe("c");
    key("ArrowDown");
    expect(sel()).toBe("d");
    key("ArrowDown");
    expect(sel()).toBe("d");
    key("ArrowUp");
    expect(sel()).toBe("c");
    key("ArrowUp");
    expect(sel()).toBe("a");
    key("ArrowUp");
    expect(sel()).toBe("a");
  });

  test("ArrowUp with nothing selected starts from the bottom", () => {
    const { key, sel } = mountList(grouped);
    key("ArrowUp");
    expect(sel()).toBe("d");
  });

  test("Enter opens; Left collapses an open group and Right expands a collapsed one", () => {
    const onOpen = vi.fn();
    const onExpand = vi.fn();
    const { key, setSel } = mountList(grouped, { onOpen, onExpand });
    setSel("c");
    key("Enter");
    expect(onOpen).toHaveBeenCalledWith("c");
    key("ArrowRight");
    expect(onExpand).not.toHaveBeenCalled();
    key("ArrowLeft");
    expect(onExpand).toHaveBeenLastCalledWith("h1");
    setSel("d");
    key("ArrowLeft");
    expect(onExpand).toHaveBeenCalledTimes(1);
    key("ArrowRight");
    expect(onExpand).toHaveBeenLastCalledWith("h2");
  });

  test("header and more rows expand on press; disabled rows never select", () => {
    const onExpand = vi.fn();
    const { result, onSelect } = mountList(grouped, { onExpand });
    fireEvent.mouseDown(result.getByText("Group one"));
    fireEvent.mouseDown(result.getByText("12 older"));
    expect(onExpand.mock.calls).toEqual([["h1"], ["m1"]]);
    fireEvent.mouseDown(result.getByText("Bravo"));
    expect(onSelect).not.toHaveBeenCalled();
    fireEvent.mouseDown(result.getByText("Alpha"));
    expect(onSelect).toHaveBeenCalledWith("a");
  });

  test("options carry their position among options only, and disabled rows say why", () => {
    const { result } = mountList(grouped);
    const opts = result.getAllByRole("option");
    expect(opts.map((o) => o.textContent)).toEqual(["Alpha", "Bravo", "Charlie", "Delta"]);
    expect(opts.map((o) => o.getAttribute("aria-posinset"))).toEqual(["1", "2", "3", "4"]);
    expect(opts.every((o) => o.getAttribute("aria-setsize") === "4")).toBe(true);
    expect(opts[1].getAttribute("aria-disabled")).toBe("true");
    expect(opts[1].title).toBe("locked");
  });

  test("the first match of the query is tinted, case-insensitively", () => {
    const { getByText } = render(() => <ListView items={[{ id: "x", label: "Forge Window" }]} highlight="WIN" />);
    const hit = getByText("Win");
    expect(hit.tagName).toBe("SPAN");
    expect(hit.style.color).toBe("var(--accent-match)");
  });

  test("an empty list says what was searched", () => {
    const { getByText } = render(() => <ListView items={[]} empty={'No projects match "zz"'} />);
    expect(getByText('No projects match "zz"')).toBeInTheDocument();
  });

  test("10 000 items mount one window of rows, with spacers holding the full height", () => {
    const { result, key, sel } = mountList(listItems(10_000));
    const opts = result.getAllByRole("option");
    expect(opts.length).toBe(noLayoutRows(22, NO_LAYOUT_VIEW));
    expect(opts[0].getAttribute("aria-setsize")).toBe("10000");
    const scroller = result.container.querySelector("[data-lv-scroll]") as HTMLElement;
    const after = scroller.lastElementChild as HTMLElement;
    expect(after.style.height).toBe(`${(10_000 - noLayoutRows(22, NO_LAYOUT_VIEW)) * 22}px`);
    // The keys walk the whole list, not just the mounted rows.
    for (let i = 0; i < 60; i++) key("ArrowDown");
    expect(sel()).toBe("i59");
  });
});

describe("Tree", () => {
  const nodes: TreeNode[] = [
    {
      id: "scene",
      label: "Scene",
      children: [
        { id: "cam", label: "Camera" },
        { id: "lights", label: "Lights", disabled: true, children: [{ id: "sun", label: "Sun" }] },
        { id: "locked", label: "Locked", disabled: true, reason: "read-only" },
      ],
    },
    { id: "assets", label: "Assets" },
  ];

  test("groups open on click, even disabled ones, and rows carry their tree position", () => {
    const onSelect = vi.fn();
    const { getByText, getAllByRole } = render(() => <Tree nodes={nodes} onSelect={onSelect} />);
    expect(getAllByRole("treeitem").length).toBe(2);
    const scene = getByText("Scene").closest("[role=treeitem]") as HTMLElement;
    expect(scene.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(scene);
    expect(scene.getAttribute("aria-expanded")).toBe("true");
    expect(onSelect).toHaveBeenLastCalledWith("scene");
    const cam = getByText("Camera").closest("[role=treeitem]") as HTMLElement;
    expect([cam.getAttribute("aria-level"), cam.getAttribute("aria-setsize"), cam.getAttribute("aria-posinset")]).toEqual([
      "2",
      "3",
      "1",
    ]);
    fireEvent.click(getByText("Lights"));
    expect(getByText("Sun").closest("[role=treeitem]")?.getAttribute("aria-level")).toBe("3");
    expect(onSelect).toHaveBeenCalledTimes(1);
    const locked = getByText("Locked").closest("[role=treeitem]") as HTMLElement;
    fireEvent.click(locked);
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(locked.getAttribute("aria-disabled")).toBe("true");
    expect(locked.title).toBe("read-only");
    expect(locked.hasAttribute("aria-expanded")).toBe(false);
    fireEvent.click(scene);
    expect(getAllByRole("treeitem").length).toBe(2);
  });

  test("defaultOpen opens groups at mount; the selected row is marked", () => {
    const { getByText } = render(() => <Tree nodes={nodes} defaultOpen={{ scene: true }} selected="cam" />);
    expect(getByText("Camera").closest("[role=treeitem]")?.getAttribute("aria-selected")).toBe("true");
  });

  test("a 10 000-node open tree mounts one window of rows", () => {
    const big: TreeNode[] = [
      { id: "root", label: "Root", children: Array.from({ length: 9_999 }, (_, i) => ({ id: `n${i}`, label: `Node ${i}` })) },
    ];
    const { getAllByRole } = render(() => <Tree nodes={big} defaultOpen={{ root: true }} />);
    const rows = getAllByRole("treeitem");
    expect(rows.length).toBe(noLayoutRows(22));
    expect(rows[1].getAttribute("aria-setsize")).toBe("9999");
  });
});

describe("Table", () => {
  const columns = [
    { id: "name", label: "Name" },
    { id: "size", label: "Size" },
  ];
  const rows: TableRow[] = [
    { id: "r1", name: "mesh.vox", size: "12 KB" },
    { id: "r2", name: "level.json", size: "3 KB" },
  ];

  test("headers sort, rows select and hover, and positions count the header row", () => {
    const onSort = vi.fn();
    const onSelect = vi.fn();
    const onHover = vi.fn();
    const { getByText, getAllByRole, getByRole } = render(() => (
      <Table columns={columns} rows={rows} sort="size" onSort={onSort} onSelect={onSelect} onHover={onHover} selected="r2" />
    ));
    expect(getByRole("table").getAttribute("aria-rowcount")).toBe("3");
    const headers = getAllByRole("columnheader");
    expect(headers[1].textContent).toBe("Size ▾");
    fireEvent.click(headers[0]);
    expect(onSort).toHaveBeenCalledWith("name");
    const body = getAllByRole("row").slice(1);
    expect(body.map((r) => r.getAttribute("aria-rowindex"))).toEqual(["2", "3"]);
    expect(body[1].getAttribute("aria-selected")).toBe("true");
    fireEvent.click(getByText("mesh.vox"));
    expect(onSelect).toHaveBeenCalledWith("r1");
    fireEvent.mouseEnter(body[0]);
    expect(onHover).toHaveBeenLastCalledWith("r1");
    expect(getAllByRole("cell").map((c) => c.textContent)).toEqual(["mesh.vox", "12 KB", "level.json", "3 KB"]);
  });

  test("render draws the cells", () => {
    const { getAllByRole } = render(() => (
      <Table columns={columns} rows={rows} selected="r1" render={(c, r, s) => `${c.id}:${r.id}:${s}`} />
    ));
    expect(getAllByRole("cell")[0].textContent).toBe("name:r1:true");
    expect(getAllByRole("cell")[3].textContent).toBe("size:r2:false");
  });

  test("10 000 rows mount one window", () => {
    const many = Array.from({ length: 10_000 }, (_, i) => ({ id: `r${i}`, name: `row ${i}`, size: i }));
    const { getAllByRole } = render(() => <Table columns={columns} rows={many} />);
    expect(getAllByRole("row").length - 1).toBe(noLayoutRows(26));
  });
});

describe("DragList", () => {
  test("moveTo moves an item to a slot counted before the move", () => {
    const a = ["a", "b", "c", "d"];
    expect(moveTo(a, 0, 2)).toEqual(["b", "a", "c", "d"]);
    expect(moveTo(a, 0, 4)).toEqual(["b", "c", "d", "a"]);
    expect(moveTo(a, 3, 0)).toEqual(["d", "a", "b", "c"]);
    expect(moveTo(a, 1, 1)).toEqual(a);
    expect(moveTo(a, 1, 2)).toEqual(a);
    expect(a).toEqual(["a", "b", "c", "d"]);
  });

  test("dropSlot rounds to the nearest gap and clamps to the list", () => {
    expect(dropSlot(-40, 23, 5)).toBe(0);
    expect(dropSlot(3, 23, 5)).toBe(0);
    expect(dropSlot(3 + 23 * 2 + 5, 23, 5)).toBe(2);
    expect(dropSlot(3 + 23 * 2 + 12, 23, 5)).toBe(3);
    expect(dropSlot(1e6, 23, 5)).toBe(5);
  });

  test("edgeStep is zero outside the band and grows toward (and past) the edge", () => {
    expect(edgeStep(DRAG_EDGE)).toBe(0);
    expect(edgeStep(200)).toBe(0);
    expect(edgeStep(DRAG_EDGE - 1)).toBe(1);
    expect(edgeStep(DRAG_EDGE / 2)).toBe(DRAG_SPEED / 2);
    expect(edgeStep(0)).toBe(DRAG_SPEED);
    expect(edgeStep(-100)).toBe(DRAG_SPEED);
  });

  test("a drag dims the source, shows the slot line and reorders on release", () => {
    const onChange = vi.fn();
    const items = [
      { id: "a", label: "Alpha" },
      { id: "b", label: "Bravo" },
      { id: "c", label: "Charlie" },
    ];
    const { getByText, container } = render(() => <DragList items={items} onChange={onChange} />);
    const alpha = getByText("Alpha").closest("[role=listitem]") as HTMLElement;
    fireEvent.mouseDown(alpha, { clientX: 5, clientY: 5 });
    expect(alpha.style.opacity).toBe("0.35");
    // jsdom has no layout: the list's top is 0, so y = 3 + 23 * 2 is slot 2.
    fireEvent.mouseMove(window, { clientX: 5, clientY: 3 + 46 });
    expect(container.querySelector("[data-drag-slot]")).not.toBeNull();
    fireEvent.mouseUp(window);
    expect(onChange).toHaveBeenCalledWith([items[1], items[0], items[2]]);
    expect(container.querySelector("[data-drag-slot]")).toBeNull();
    expect(alpha.style.opacity).toBe("1");
  });

  test("rows carry their list position; 10 000 items mount one window", () => {
    const many = Array.from({ length: 10_000 }, (_, i) => ({ id: `d${i}`, label: `Drag ${i}` }));
    const { getAllByRole } = render(() => <DragList items={many} />);
    const rows = getAllByRole("listitem");
    expect(rows.length).toBe(noLayoutRows(23));
    expect([rows[4].getAttribute("aria-posinset"), rows[4].getAttribute("aria-setsize")]).toEqual(["5", "10000"]);
  });
});

describe("AssetGrid", () => {
  test("gridColumns matches auto-fill with a 7px gap", () => {
    expect(gridColumns(0, 82)).toBe(1);
    expect(gridColumns(82, 82)).toBe(1);
    expect(gridColumns(170, 82)).toBe(1);
    expect(gridColumns(171, 82)).toBe(2);
    expect(gridColumns(400, 82)).toBe(4);
  });

  test("tiles select and carry their position; 10 000 assets mount whole grid rows of one window", () => {
    const onSelect = vi.fn();
    const many = Array.from({ length: 10_000 }, (_, i) => ({ id: `a${i}`, label: `Asset ${i}` }));
    const { getAllByRole, getByText } = render(() => <AssetGrid items={many} onSelect={onSelect} selected="a1" />);
    const tiles = getAllByRole("listitem");
    // No layout: four columns, rows of 82 + 27 + 7 px.
    expect(tiles.length).toBe(noLayoutRows(82 + 27 + 7) * 4);
    expect(tiles[2].getAttribute("aria-posinset")).toBe("3");
    expect(tiles[1].style.background).toBe("var(--accent)");
    fireEvent.click(getByText("Asset 3"));
    expect(onSelect).toHaveBeenCalledWith("a3");
  });
});

describe("chartKit", () => {
  test("niceMax rounds up to a value that divides into thirds", () => {
    expect(niceMax(0)).toBe(1);
    expect(niceMax(-3)).toBe(1);
    expect(niceMax(100)).toBe(120);
    expect(niceMax(7)).toBe(7.5);
    expect(niceMax(950)).toBe(1200);
    expect(niceMax(0.25)).toBeCloseTo(0.3);
  });

  test("reduceColumns keeps a min and max per pixel column, and gaps", () => {
    const n = 10_000;
    const vals: (number | null)[] = Array.from({ length: n }, (_, i) => Math.sin(i / 50) * 100);
    vals[5000] = null;
    const px = (x: number) => (x / n) * 100;
    const out = reduceColumns(n, (i) => i, vals, px, 100);
    expect(out.length).toBeLessThanOrEqual(2 * 100 + 1);
    expect(out.some(([, v]) => v == null)).toBe(true);
    // Every column's extremes survive.
    const col0 = vals.slice(0, 100) as number[];
    const kept = out.filter(([x]) => x < 100).map(([, v]) => v);
    expect(kept).toContain(Math.max(...col0));
    expect(kept).toContain(Math.min(...col0));
    // Small series pass through untouched.
    expect(reduceColumns(3, (i) => i, [1, null, 3], px, 100)).toEqual([
      [0, 1],
      [1, null],
      [2, 3],
    ]);
  });

  test("timeTicks snaps to whole local hours, and days past the hour budget", () => {
    const x0 = new Date(2026, 0, 5, 0, 30).getTime();
    const hours = timeTicks(x0, x0 + 6 * 3600e3, 10);
    expect(hours.map((t) => t.label)).toEqual(["01:00", "02:00", "03:00", "04:00", "05:00", "06:00"]);
    const days = timeTicks(x0, x0 + 4 * 864e5, 6);
    expect(days.map((t) => new Date(t.x).getHours())).toEqual([0, 0, 0, 0]);
    expect(days[0].label).toBe("Jan 6");
  });
});

describe("createPointGrid", () => {
  test("finds the same nearest point as a full scan, looking at a small fraction of 10 000", () => {
    let seed = 7;
    const rnd = () => {
      seed = (seed * 1103515245 + 12345) % 2147483648;
      return seed / 2147483648;
    };
    const n = 10_000;
    const xs = new Float64Array(n);
    const ys = new Float64Array(n);
    for (let i = 0; i < n; i++) {
      xs[i] = Math.round(rnd() * 1600) / 2;
      ys[i] = Math.round(rnd() * 400) / 2;
    }
    const grid = createPointGrid(xs, ys, 10);
    let visited = 0;
    for (let q = 0; q < 500; q++) {
      const x = rnd() * 800;
      const y = rnd() * 200;
      let best: number | null = null;
      let bd = 100;
      for (let i = 0; i < n; i++) {
        const d = (xs[i] - x) ** 2 + (ys[i] - y) ** 2;
        if (d < bd) {
          bd = d;
          best = i;
        }
      }
      expect(grid.nearest(x, y, 10)).toBe(best);
      visited += grid.visited;
    }
    // Nine 10px cells of an 800×200 field hold ~0.56% of the points.
    expect(visited / 500).toBeLessThan(n / 50);
  });

  test("ties go to the lower index; nothing within reach is null", () => {
    const grid = createPointGrid([5, 15, 5], [5, 5, 5], 10);
    expect(grid.nearest(10, 5, 10)).toBe(0);
    expect(grid.nearest(5, 5, 10)).toBe(0);
    expect(grid.nearest(100, 100, 10)).toBeNull();
    expect(grid.nearest(25, 5, 10)).toBeNull();
  });
});

describe("BarChart canvas layers", () => {
  const geoOf = (hs: number[], clipped = -1): Geo[] => hs.map((h, i) => ({ segs: [], h, clipped: i === clipped, r: null, t: h }));
  const barsOf = (n: number, current = -1): Bar[] => Array.from({ length: n }, (_, i) => ({ label: `${i}`, segments: [], current: i === current }));
  const frame = (slot: number, dpr = 1) => ({ cx: (i: number) => (i + 0.5) * slot, gutter: 0, dpr, slot });

  test("every bar is drawn while each has a device-pixel column", () => {
    const g = geoOf([1, 2, 3, 4]);
    expect(Array.from(layerBars(g, barsOf(4), frame(1)))).toEqual([0, 1, 2, 3]);
    // Half a CSS px per bar is still a whole device pixel at dpr 2.
    expect(Array.from(layerBars(g, barsOf(4), frame(0.5, 2)))).toEqual([0, 1, 2, 3]);
  });

  test("denser than the pixels: the tallest per column, plus the running and clipped bars", () => {
    // Four bars per column, two columns.
    const g = geoOf([1, 9, 3, 2, 5, 4, 8, 1], 2);
    const drawn = Array.from(layerBars(g, barsOf(8, 7), frame(0.25)));
    expect(drawn).toEqual([1, 2, 6, 7]);
  });

  test("10 000 bars over 500 columns keep one bar a column", () => {
    const n = 10_000;
    const g = geoOf(Array.from({ length: n }, (_, i) => (i * 7919) % 97));
    const drawn = layerBars(g, barsOf(n), frame(500 / n));
    expect(drawn.length).toBe(500);
    for (let k = 1; k < drawn.length; k++) expect(drawn[k]).toBeGreaterThan(drawn[k - 1]);
  });

  test("overlay points: each column's lowest and highest, and the points either side of a gap", () => {
    expect(Array.from(layerPoints([1, 2, 3], 3, frame(1)))).toEqual([0, 1, 2]);
    // Columns of four: [5, 1, 9, 3] and [4, null, 6, 2].
    const values = [5, 1, 9, 3, 4, null, 6, 2];
    expect(Array.from(layerPoints(values, 8, frame(0.25)))).toEqual([1, 2, 4, 5, 6, 7]);
  });
});
