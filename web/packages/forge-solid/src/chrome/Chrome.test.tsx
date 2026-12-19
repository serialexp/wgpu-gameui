import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { FloatingWindow } from "../windows/FloatingWindow.tsx";
import { type ConsoleLine, Console, consoleRows, createConsoleRows } from "./Console.tsx";
import { ContextMenu } from "./ContextMenu.tsx";
import { DockPanel } from "./DockPanel.tsx";
import { MenuBar } from "./MenuBar.tsx";
import { isStatusZone, StatusBar } from "./StatusBar.tsx";
import { StatusDetail } from "./StatusDetail.tsx";
import { dockFlow, nearestEdge, ToolRail } from "./ToolRail.tsx";
import { UndoHistory, type UndoStep } from "./UndoHistory.tsx";

// jsdom has no layout: a virtual window assumes a 600px view plus 240px of overscan, so at most
// ceil(840 / rowHeight) + 1 rows mount whatever the length.
const jsdomBound = (rowH: number) => Math.ceil((600 + 240) / rowH) + 1;

const L = (level: ConsoleLine["level"], msg: string, extra: Partial<ConsoleLine> = {}): ConsoleLine => ({
  t: "12:00:00",
  level,
  msg,
  ...extra,
});

describe("consoleRows", () => {
  const lines = [
    L("info", "a", { source: "io" }),
    L("info", "a", { source: "io", t: "12:00:01" }),
    L("info", "a", { source: "gpu" }),
    L("debug", "d"),
    L("warn", "Bridge stale"),
    L("warn", "Bridge stale"),
  ];
  test("collapses consecutive identical lines (level, message and source) into a counted run", () => {
    const rows = consoleRows(lines, { info: true, warn: true }, "", true);
    expect(rows.map((r) => [r.msg, r.source, r.n, r.id, r.last])).toEqual([
      ["a", "io", 2, 0, 1],
      ["a", "gpu", 1, 2, 2],
      ["Bridge stale", undefined, 2, 4, 5],
    ]);
    expect(rows[0].t).toBe("12:00:01");
  });
  test("levels and the case-blind query (over message and source) filter before collapsing", () => {
    expect(consoleRows(lines, { info: true }, "GPU", true).map((r) => r.id)).toEqual([2]);
    expect(consoleRows(lines, { debug: true, warn: true }, "", false)).toHaveLength(3);
  });
});

/** `lines` behind a proxy that counts the elements read. */
function counted(lines: ConsoleLine[], reads: { n: number }): ConsoleLine[] {
  return new Proxy(lines, {
    get(target, p, r) {
      if (typeof p === "string" && /^\d+$/.test(p)) reads.n++;
      return Reflect.get(target, p, r);
    },
  });
}

describe("createConsoleRows", () => {
  const levels = { info: true, warn: true };
  test("an append reads only the appended lines, and matches a full pass", () => {
    const rows = createConsoleRows();
    const base = Array.from({ length: 10_000 }, (_, i) => L("info", `line ${i}`));
    rows(base, levels, "", true);
    const reads = { n: 0 };
    let next = base;
    for (let i = 0; i < 100; i++) {
      next = [...next, L(i % 3 ? "info" : "warn", `more ${i >> 1}`)];
      rows(counted(next, reads), levels, "", true);
    }
    // Each append reads its one line, and both ends of the old and new arrays to see the old
    // lines are kept: 5 reads, where a full pass reads 10 000.
    expect(reads.n).toBeLessThanOrEqual(100 * 5);
    expect(rows(next, levels, "", true)).toEqual(consoleRows(next, levels, "", true));
  });

  test("a repeat appended to a collapsed run gets a new row object; the old one is unchanged", () => {
    const rows = createConsoleRows();
    const a = [L("warn", "x"), L("warn", "x")];
    const first = rows(a, levels, "", true);
    const before = first[0];
    const after = rows([...a, L("warn", "x", { t: "12:00:09" })], levels, "", true);
    expect(after[0]).not.toBe(before);
    expect([before.n, after[0].n, after[0].t]).toEqual([2, 3, "12:00:09"]);
  });

  test("new filters, or lines that don't extend the old ones, rebuild", () => {
    const rows = createConsoleRows();
    const a = [L("info", "a"), L("warn", "b")];
    expect(rows(a, levels, "", true)).toHaveLength(2);
    expect(rows(a, { warn: true }, "", true)).toHaveLength(1);
    expect(rows([L("info", "c")], { warn: true }, "", true)).toHaveLength(0);
    expect(rows([L("info", "c"), L("info", "d")], levels, "", true).map((r) => r.msg)).toEqual(["c", "d"]);
  });
});

describe("Console", () => {
  test("level chips carry counts and filter; debug starts hidden", () => {
    const lines = [L("debug", "dbg"), L("info", "hello"), L("error", "boom")];
    const { getByText, queryByText, getAllByText } = render(() => <Console lines={lines} height={200} />);
    expect(queryByText("dbg")).toBeNull();
    getByText("hello");
    expect(getAllByText("1")).toHaveLength(3);
    fireEvent.click(getByText("debug"));
    getByText("dbg");
    // The first "info" is the chip; the row's level column also says "info".
    fireEvent.click(getAllByText("info")[0]);
    expect(queryByText("hello")).toBeNull();
  });

  test("the search filters and highlights the match", () => {
    const { container, getByPlaceholderText, queryByText } = render(() => (
      <Console lines={[L("info", "compiled water.wgsl"), L("info", "loaded level")]} height={200} />
    ));
    fireEvent.input(getByPlaceholderText("Filter messages"), { target: { value: "WATER" } });
    expect(queryByText(/loaded level/)).toBeNull();
    const hit = [...container.querySelectorAll("span")].find((s) => s.textContent === "water");
    expect(hit?.style.textDecoration).toBe("underline");
  });

  test("a row with detail opens it on click; repeats show ×n", () => {
    const lines = [L("error", "foam.wgsl:42", { detail: "stack\ntrace" }), L("warn", "x"), L("warn", "x"), L("warn", "x")];
    const { getByText, queryByText } = render(() => <Console lines={lines} height={200} />);
    getByText("×3");
    expect(queryByText(/stack/)).toBeNull();
    fireEvent.click(getByText("foam.wgsl:42"));
    expect(getByText(/stack/).tagName).toBe("PRE");
    fireEvent.click(getByText("foam.wgsl:42"));
    expect(queryByText(/stack/)).toBeNull();
  });

  test("empty and filtered-out states; clear is disabled when empty", () => {
    const onClear = vi.fn();
    const [lines, setLines] = createSignal<ConsoleLine[]>([]);
    const { getByText, getByTitle } = render(() => <Console lines={lines()} onClear={onClear} height={200} />);
    getByText("Console is empty");
    setLines([L("debug", "only debug")]);
    getByText("No messages match the filters");
    fireEvent.click(getByTitle("Clear console"));
    expect(onClear).toHaveBeenCalledTimes(1);
  });

  test("a burst of 100 appends to 10 000 lines reads only the new lines and scrolls the log once", async () => {
    const base = Array.from({ length: 10_000 }, (_, i) => L("info", `line ${i}`));
    const [lines, setLines] = createSignal(base);
    const { container } = render(() => <Console lines={lines()} height={300} />);
    await new Promise((r) => requestAnimationFrame(r));
    const log = container.querySelector("[role=log]") as HTMLElement;
    const writes = vi.spyOn(log, "scrollTop", "set");
    const reads = { n: 0 };
    let next = base;
    for (let i = 0; i < 100; i++) {
      next = [...next, L("info", `more ${i}`)];
      setLines(counted(next, reads));
    }
    // Rows and level counts each read the appended line and the arrays' ends: a dozen reads per
    // append, where a pass over the lines reads 10 000.
    expect(reads.n).toBeLessThanOrEqual(100 * 12);
    expect(writes).not.toHaveBeenCalled();
    await new Promise((r) => requestAnimationFrame(r));
    expect(writes).toHaveBeenCalledTimes(1);
    writes.mockRestore();
  });

  test("10 000 lines mount a window of rows; the rows are computed in one pass per change", () => {
    const lines = Array.from({ length: 10_000 }, (_, i) => L("info", `line ${i}`));
    const { container } = render(() => <Console lines={lines} height={300} />);
    const log = container.querySelector("[role=log]") as HTMLElement;
    const rendered = log.querySelectorAll("div[style*='height: 19px']").length;
    expect(rendered).toBeGreaterThan(0);
    expect(rendered).toBeLessThanOrEqual(jsdomBound(19));
  });
});

const steps = (n: number): UndoStep[] => Array.from({ length: n }, (_, i) => ({ id: `s${i}`, label: `Step ${i}` }));

describe("UndoHistory", () => {
  test("arrow keys, Home and End jump, clamped; the header counts the redo tail", () => {
    const [index, setIndex] = createSignal(3);
    const onJump = vi.fn((i: number) => setIndex(i));
    const { getByRole, getByText } = render(() => <UndoHistory steps={steps(5)} index={index()} onJump={onJump} />);
    getByText(/3 \/ 5 · 2 to redo/);
    const list = getByRole("listbox", { name: "Undo history" });
    fireEvent.keyDown(list, { key: "ArrowUp" });
    expect(index()).toBe(2);
    fireEvent.keyDown(list, { key: "End" });
    expect(index()).toBe(5);
    fireEvent.keyDown(list, { key: "ArrowDown" });
    expect(onJump).toHaveBeenCalledTimes(2);
    fireEvent.keyDown(list, { key: "Home" });
    expect(index()).toBe(0);
  });

  test("row 0 is the opened state; options are positioned and the current one is selected and active", () => {
    const { getAllByRole, getByRole } = render(() => <UndoHistory steps={steps(3)} index={1} base="Opened Level_01" />);
    const opts = getAllByRole("option");
    expect(opts[0].textContent).toContain("Opened Level_01");
    expect(opts[1].getAttribute("aria-selected")).toBe("true");
    expect(opts[1].getAttribute("aria-posinset")).toBe("2");
    expect(opts[1].getAttribute("aria-setsize")).toBe("4");
    expect(getByRole("listbox").getAttribute("aria-activedescendant")).toBe(opts[1].id);
  });

  test("a mousedown on a row jumps to it; saved and unsaved marks follow savedAt", () => {
    const onJump = vi.fn();
    const [savedAt, setSavedAt] = createSignal<number | null>(1);
    const { getByText, queryByText } = render(() => (
      <UndoHistory steps={steps(3)} index={1} savedAt={savedAt()} onJump={onJump} />
    ));
    expect(queryByText("unsaved")).toBeNull();
    getByText("saved");
    fireEvent.mouseDown(getByText("Step 2"));
    expect(onJump).toHaveBeenCalledWith(3);
    setSavedAt(null);
    getByText("unsaved");
  });

  test("10 000 steps mount a window around the current step", () => {
    const { getAllByRole } = render(() => <UndoHistory steps={steps(10_000)} index={0} height={300} />);
    expect(getAllByRole("option").length).toBeLessThanOrEqual(jsdomBound(21));
  });
});

describe("ContextMenu", () => {
  const items = [{ label: "Cut" }, { label: "Copy" }];
  test("selecting an item reports it and closes; Escape and an outside press close", () => {
    const onSelect = vi.fn();
    const onClose = vi.fn();
    const { getByText } = render(() => <ContextMenu x={10} y={10} items={items} onSelect={onSelect} onClose={onClose} />);
    fireEvent.mouseDown(getByText("Copy"));
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.click(getByText("Copy"));
    expect(onSelect).toHaveBeenCalledWith("Copy");
    expect(onClose).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(2);
    fireEvent.mouseDown(document.body);
    expect(onClose).toHaveBeenCalledTimes(3);
  });
});

describe("MenuBar", () => {
  const menus = [
    { label: "File", items: [{ label: "Save" }] },
    { label: "Edit", items: [{ label: "Undo" }] },
  ];
  test("mousedown opens; hovering another title switches; selecting reports item and menu and closes", () => {
    const onSelect = vi.fn();
    const { getByText, queryByText } = render(() => <MenuBar menus={menus} document="Level.scene" dirty onSelect={onSelect} />);
    expect(queryByText("Save")).toBeNull();
    fireEvent.mouseDown(getByText("File"));
    getByText("Save");
    fireEvent.mouseEnter(getByText("Edit").parentElement as HTMLElement);
    expect(queryByText("Save")).toBeNull();
    fireEvent.click(getByText("Undo"));
    expect(onSelect).toHaveBeenCalledWith("Undo", "Edit");
    expect(queryByText("Undo")).toBeNull();
  });

  test("hovering does not open while closed; Escape and an outside press close", () => {
    const { getByText, queryByText } = render(() => <MenuBar menus={menus} />);
    fireEvent.mouseEnter(getByText("File").parentElement as HTMLElement);
    expect(queryByText("Save")).toBeNull();
    fireEvent.mouseDown(getByText("File"));
    fireEvent.keyDown(window, { key: "Escape" });
    expect(queryByText("Save")).toBeNull();
    fireEvent.mouseDown(getByText("File"));
    fireEvent.mouseDown(document.body);
    expect(queryByText("Save")).toBeNull();
    getByText("FORGE");
  });
});

describe("StatusBar", () => {
  test("isStatusZone tells zone objects from nodes", () => {
    expect(isStatusZone({ content: "x" })).toBe(true);
    expect(isStatusZone("x")).toBe(false);
    expect(isStatusZone(document.createElement("span"))).toBe(false);
  });

  test("toggles report their id; a zone with detail opens one drop-up at a time", () => {
    const onToggle = vi.fn();
    const { getByText, queryByRole, getAllByRole } = render(() => (
      <StatusBar
        toggles={[{ id: "l", glyph: "L", on: true }]}
        onToggle={onToggle}
        zones={["plain", { id: "conn", content: "connected", detail: <span>conn detail</span> }]}
        right={[{ id: "fps", content: "60 fps", detail: <span>fps detail</span> }]}
      />
    ));
    fireEvent.click(getByText("L"));
    expect(onToggle).toHaveBeenCalledWith("l");
    getByText("plain");
    const [conn, fps] = getAllByRole("button");
    fireEvent.click(conn);
    expect(conn.getAttribute("aria-expanded")).toBe("true");
    getByText("conn detail");
    fireEvent.click(fps);
    expect(queryByRole("dialog")?.textContent).toBe("fps detail");
    fireEvent.mouseDown(getByText("fps detail"));
    getByText("fps detail");
    fireEvent.click(fps);
    expect(queryByRole("dialog")).toBeNull();
  });

  test("Escape and an outside press close the drop-up; a press on its zone does not reach the window", () => {
    const { getByRole, queryByRole } = render(() => <StatusBar zones={[{ content: "mem", detail: "detail" }]} />);
    fireEvent.click(getByRole("button"));
    fireEvent.mouseDown(getByRole("button"));
    getByRole("dialog");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(queryByRole("dialog")).toBeNull();
    fireEvent.click(getByRole("button"));
    fireEvent.mouseDown(document.body);
    expect(queryByRole("dialog")).toBeNull();
  });
});

describe("StatusDetail", () => {
  test("sections in order with rules between all but title and the first section", () => {
    const { container, getByText } = render(() => (
      <StatusDetail
        title="Memory"
        meta="5.1 / 16 GB"
        total={16}
        stack={[{ label: "Textures", value: 4, display: "4 GB", hue: 230 }]}
        rows={[{ label: "disk", value: "71%", meter: 0.71, tone: "warn" }]}
        spark={[10, 20]}
        budget={15}
        sparkUnit=" ms"
        footer={<span>foot</span>}
      />
    ));
    const root = container.firstElementChild as HTMLElement;
    // title, stack, rule, rows, rule, spark, rule, footer
    expect(root.children).toHaveLength(8);
    expect(getByText("Textures").previousElementSibling).not.toBeNull();
    expect((container.querySelector("[title=Textures]") as HTMLElement).style.width).toBe("25%");
    getByText("2 frames");
    getByText(/budget 15 ms/);
  });

  test("without a title the second section gets a rule; spark bars over budget turn warn", () => {
    const { container } = render(() => <StatusDetail rows={[{ label: "a", value: "b" }]} spark={[5, 30]} budget={10} />);
    const root = container.firstElementChild as HTMLElement;
    expect(root.children).toHaveLength(3);
    const bars = [...container.querySelectorAll("span[style*='min-width: 1px']")] as HTMLElement[];
    expect(bars.map((b) => b.style.background)).toEqual(["var(--accent)", "var(--warn-rule)"]);
  });
});

describe("ToolRail", () => {
  test("nearestEdge picks the edge by diagonal zones; dockFlow puts the rail first on that edge", () => {
    const r = { left: 0, top: 0, width: 200, height: 100 };
    expect(nearestEdge(r, 10, 50)).toBe("left");
    expect(nearestEdge(r, 190, 50)).toBe("right");
    expect(nearestEdge(r, 100, 5)).toBe("top");
    expect(nearestEdge(r, 100, 95)).toBe("bottom");
    expect(dockFlow("bottom")).toBe("column-reverse");
  });

  test("tools latch to value and report changes; toggles latch on their own", () => {
    const onChange = vi.fn();
    const onToggle = vi.fn();
    const { getByText, getByRole } = render(() => (
      <ToolRail
        tools={[{ id: "move", glyph: "M", label: "Move", shortcut: "W" }, { separator: true, id: "s" }, { id: "snap", glyph: "S", toggle: true }]}
        value="move"
        toggles={{ snap: true }}
        onChange={onChange}
        onToggle={onToggle}
        edge="top"
      />
    ));
    expect(getByRole("toolbar").getAttribute("aria-orientation")).toBe("horizontal");
    fireEvent.click(getByText("M"));
    expect(onChange).toHaveBeenCalledWith("move");
    fireEvent.click(getByText("S"));
    expect(onToggle).toHaveBeenCalledWith("snap", false);
  });

  test("the grip re-docks live to the nearest edge of the parent", () => {
    const onEdgeChange = vi.fn();
    const { getByTitle, getByRole } = render(() => (
      <div>
        <ToolRail tools={[]} onEdgeChange={onEdgeChange} />
      </div>
    ));
    const host = getByRole("toolbar").parentElement as HTMLElement;
    host.getBoundingClientRect = () => ({ left: 0, top: 0, width: 200, height: 100 }) as DOMRect;
    fireEvent.pointerDown(getByTitle("Drag to dock"), { button: 0 });
    fireEvent.pointerMove(window, { clientX: 100, clientY: 95 });
    fireEvent.pointerMove(window, { clientX: 100, clientY: 96 });
    expect(onEdgeChange.mock.calls).toEqual([["bottom"]]);
    fireEvent.pointerUp(window);
    fireEvent.pointerMove(window, { clientX: 190, clientY: 50 });
    expect(onEdgeChange).toHaveBeenCalledTimes(1);
  });
});

describe("DockPanel", () => {
  test("tabs select, show counts, dim the dragged tab and draw the drop slot", () => {
    const onTab = vi.fn();
    const onDrag = vi.fn();
    const { getByText, container } = render(() => (
      <DockPanel
        tabs={["Outliner", { id: "layers", label: "Layers", count: 3 }]}
        value="layers"
        onTab={onTab}
        onTabDragStart={onDrag}
        draggingTab="Outliner"
        dropSlot={2}
      />
    ));
    fireEvent.click(getByText("Outliner"));
    expect(onTab).toHaveBeenCalledWith("Outliner");
    fireEvent.mouseDown(getByText("Layers"));
    expect(onDrag.mock.calls[0][0]).toBe("layers");
    getByText("3");
    expect(getByText("Outliner").style.opacity).toBe("0.35");
    expect(container.querySelectorAll("span[style*='var(--accent-tick)']")).toHaveLength(1);
  });

  test("children when there are tabs and no rows; the empty hint without tabs; drop overlays", () => {
    const [tabs, setTabs] = createSignal<string[]>(["Console"]);
    const [refused, setRefused] = createSignal<string | undefined>();
    const { getByText, queryByText } = render(() => (
      <DockPanel tabs={tabs()} dropTarget dropRefused={refused()} onClose={() => {}}>
        <span>body</span>
      </DockPanel>
    ));
    getByText("body");
    getByText("dock as tab");
    setRefused("Operation windows never dock");
    getByText("can't dock");
    setTabs([]);
    expect(queryByText("body")).toBeNull();
    getByText("Drag a tab here");
  });

  test("10 000 rows mount a window", () => {
    const rows = Array.from({ length: 10_000 }, (_, i) => ({ label: `Row ${i}` }));
    const { getAllByText } = render(() => <DockPanel tabs={["Outliner"]} rows={rows} height={300} />);
    expect(getAllByText(/^Row \d+$/).length).toBeLessThanOrEqual(jsdomBound(21));
  });
});

describe("FloatingWindow", () => {
  test("double-clicking the title or its disclosure shades it to the title bar", () => {
    const onCollapse = vi.fn();
    const { getByText, queryByText, getByTitle } = render(() => (
      <FloatingWindow title="Bake" onCollapse={onCollapse} footer={<span>Apply</span>}>
        <span>body</span>
      </FloatingWindow>
    ));
    getByText("Apply");
    fireEvent.dblClick(getByText("Bake").parentElement as HTMLElement);
    expect(queryByText("body")).toBeNull();
    expect(queryByText("Apply")).toBeNull();
    expect(onCollapse).toHaveBeenLastCalledWith(true);
    fireEvent.click(getByTitle("Expand"));
    getByText("body");
  });

  test("a press focuses the window, but not through a title key; the panel kind draws a tab chip", () => {
    const onFocus = vi.fn();
    const onClose = vi.fn();
    const { getByText, getByTitle } = render(() => (
      <FloatingWindow kind="panel" title="Brush" onFocus={onFocus} onClose={onClose} onDock={() => {}} />
    ));
    getByText("⠿");
    getByTitle("Return to dock");
    fireEvent.mouseDown(getByTitle("Close"));
    expect(onFocus).not.toHaveBeenCalled();
    fireEvent.click(getByTitle("Close"));
    expect(onClose).toHaveBeenCalledTimes(1);
    fireEvent.mouseDown(getByText("Brush"));
    expect(onFocus).toHaveBeenCalledTimes(1);
  });

  test("x and y follow their props; collapsed is controlled", () => {
    const [x, setX] = createSignal(24);
    const { getByText } = render(() => (
      <FloatingWindow title="W" x={x()} collapsed>
        <span>body</span>
      </FloatingWindow>
    ));
    const win = getByText("W").parentElement?.parentElement as HTMLElement;
    expect(win.style.left).toBe("24px");
    setX(80);
    expect(win.style.left).toBe("80px");
    fireEvent.dblClick(getByText("W").parentElement as HTMLElement);
    expect(win.textContent).not.toContain("body");
  });
});
