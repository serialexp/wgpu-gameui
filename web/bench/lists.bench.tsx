// The virtualised lists at 10 000 rows: mount, select, filter, scroll, a console's appends and a
// drag's auto-scroll. Budget: one 60 Hz frame (16.7 ms) of main-thread time per operation
// (docs/design/forge-web.md, "Performance").

import { createSignal, type JSX } from "solid-js";
import { beforeAll, test } from "vitest";
import { Console } from "../packages/forge-solid/src/chrome/Console.tsx";
import { DragList } from "../packages/forge-solid/src/data/DragList.tsx";
import { ListView } from "../packages/forge-solid/src/data/ListView.tsx";
import { Table } from "../packages/forge-solid/src/data/Table.tsx";
import { Tree } from "../packages/forge-solid/src/data/Tree.tsx";
import type { VirtualHandle } from "../packages/forge-solid/src/foundation/virtual.ts";
import {
  consoleLine,
  consoleLines,
  dragItems,
  listItems,
  SCALE as N,
  tableRows,
  treeNodes,
} from "../packages/forge-solid/src/scale.test-util.ts";
import { loadForge, type Mounted, measure, mount, mouse, scrollerOf, scrollTo, settle, typeInto } from "./harness.tsx";

beforeAll(loadForge);

const VIEW = 300;

/** A fixed-size panel, as an app would give the list. */
function Panel(props: { children: JSX.Element; scroll?: boolean }) {
  return (
    <div
      style={{
        height: `${VIEW}px`,
        width: "480px",
        display: props.scroll ? "block" : "flex",
        "flex-direction": "column",
        "overflow-y": props.scroll ? "auto" : "visible",
      }}
    >
      {props.children}
    </div>
  );
}

test("ListView", async ({ bench }) => {
  const items = listItems(N);
  let m: Mounted | undefined;
  await measure(bench, "listview.10k.mount.frame", () => {
    m = mount(() => (
      <Panel>
        <ListView items={items} />
      </Panel>
    ));
  }, { afterEach: () => m?.dispose() });

  const [sel, setSel] = createSignal<string | undefined>("i3");
  const [shown, setShown] = createSignal(items);
  const [hl, setHl] = createSignal<string | undefined>();
  let handle: VirtualHandle | undefined;
  m = mount(() => (
    <Panel>
      <ListView items={shown()} selected={sel()} onSelect={setSel} highlight={hl()} ref={(h) => (handle = h)} />
    </Panel>
  ));
  await settle();
  let flip = false;
  await measure(bench, "listview.10k.select.frame", () => {
    flip = !flip;
    setSel(flip ? "i5" : "i3");
  });
  await measure(bench, "listview.10k.scrolltoindex.frame", () => {
    flip = !flip;
    handle?.scrollToIndex(flip ? 8000 : 2000);
  });
  // The caller filters (ListView only highlights): 1 111 of the 10 000 labels contain "Item 9".
  const matching = items.filter((x) => x.label.includes("Item 9"));
  await measure(bench, "listview.10k.filter.frame", () => {
    flip = !flip;
    setShown(flip ? matching : items);
    setHl(flip ? "Item 9" : undefined);
  });
  m.dispose();
});

test("Tree", async ({ bench }) => {
  const nodes = treeNodes(N);
  let m: Mounted | undefined;
  await measure(bench, "tree.10k.mount.frame", () => {
    m = mount(() => (
      <Panel scroll>
        <Tree nodes={nodes} defaultOpen={{ root: true }} />
      </Panel>
    ));
  }, { afterEach: () => m?.dispose() });

  const [sel, setSel] = createSignal<string | undefined>("n1");
  let handle: VirtualHandle | undefined;
  m = mount(() => (
    <Panel scroll>
      <Tree nodes={nodes} defaultOpen={{ root: true }} selected={sel()} onSelect={setSel} ref={(h) => (handle = h)} />
    </Panel>
  ));
  await settle();
  const root = [...m.el.querySelectorAll<HTMLElement>("[data-vrow]")].find((r) => r.textContent?.includes("Root")) as HTMLElement;
  let flip = false;
  await measure(bench, "tree.10k.select.frame", () => {
    flip = !flip;
    setSel(flip ? "n3" : "n1");
  });
  await measure(bench, "tree.10k.scrolltoindex.frame", () => {
    flip = !flip;
    handle?.scrollToIndex(flip ? 8000 : 2000);
  });
  handle?.scrollToIndex(0);
  await settle();
  // Collapsing drops 9 999 rows from the window's model; expanding brings them back.
  await measure(bench, "tree.10k.toggle.frame", () => root.click());
  m.dispose();
});

test("Table", async ({ bench }) => {
  const rows = tableRows(N);
  const columns = [
    { id: "name", label: "Name" },
    { id: "size", label: "Size" },
  ];
  let m: Mounted | undefined;
  await measure(bench, "table.10k.mount.frame", () => {
    m = mount(() => (
      <Panel scroll>
        <Table columns={columns} rows={rows} />
      </Panel>
    ));
  }, { afterEach: () => m?.dispose() });

  const reversed = [...rows].reverse();
  const [shown, setShown] = createSignal(rows);
  const [sort, setSort] = createSignal("name");
  const [sel, setSel] = createSignal<string | undefined>("r1");
  let handle: VirtualHandle | undefined;
  m = mount(() => (
    <Panel scroll>
      <Table columns={columns} rows={shown()} sort={sort()} onSort={setSort} selected={sel()} onSelect={setSel} ref={(h) => (handle = h)} />
    </Panel>
  ));
  await settle();
  let flip = false;
  await measure(bench, "table.10k.select.frame", () => {
    flip = !flip;
    setSel(flip ? "r3" : "r1");
  });
  await measure(bench, "table.10k.scrolltoindex.frame", () => {
    flip = !flip;
    handle?.scrollToIndex(flip ? 7500 : 2500);
  });
  // The caller sorts (Table only shows the sorted column): the rows reversed.
  await measure(bench, "table.10k.sort.frame", () => {
    flip = !flip;
    setShown(flip ? reversed : rows);
    setSort(flip ? "size" : "name");
  });
  m.dispose();
});

test("Console", async ({ bench }) => {
  const base = consoleLines(N);
  let m: Mounted | undefined;
  await measure(bench, "console.10k.mount.frame", () => {
    m = mount(() => <Console lines={base} height={VIEW + 30} />);
  }, { afterEach: () => m?.dispose() });

  const [lines, setLines] = createSignal(base);
  m = mount(() => <Console lines={lines()} height={VIEW + 30} />);
  await settle();
  let next = N;
  // Each sample starts again from 10 000 lines, so the log doesn't grow across samples.
  const reset = () => {
    setLines(base);
    next = N;
  };
  await measure(bench, "console.10k.append1.frame", () => setLines((l) => [...l, consoleLine(next++)]), { beforeEach: reset });
  await measure(
    bench,
    "console.10k.append100.frame",
    () => {
      for (let i = 0; i < 100; i++) setLines((l) => [...l, consoleLine(next++)]);
    },
    { beforeEach: reset },
  );
  reset();
  await settle();
  const search = m.el.querySelector("input") as HTMLInputElement;
  let flip = false;
  // "line 9" matches 1 111 of the lines.
  await measure(bench, "console.10k.filter.frame", () => {
    flip = !flip;
    typeInto(search, flip ? "line 9" : "");
  });
  typeInto(search, "");
  await settle();
  const log = m.el.querySelector("[role=log]") as HTMLElement;
  await measure(bench, "console.10k.scroll.frame", () => {
    flip = !flip;
    scrollTo(log, flip ? 0 : log.scrollHeight);
  });
  m.dispose();
});

test("DragList", async ({ bench }) => {
  const items = dragItems(N);
  let m: Mounted | undefined;
  await measure(bench, "draglist.10k.mount.frame", () => {
    m = mount(() => (
      <Panel scroll>
        <DragList items={items} />
      </Panel>
    ));
  }, { afterEach: () => m?.dispose() });

  m = mount(() => (
    <Panel scroll>
      <DragList items={items} />
    </Panel>
  ));
  await settle();
  const first = [...m.el.querySelectorAll<HTMLElement>("[role=listitem]")][0];
  const scroller = scrollerOf(first);
  const fr = first.getBoundingClientRect();
  mouse(first, "mousedown", fr.left + 10, fr.top + 5);
  mouse(window, "mousemove", fr.left + 10, scroller.getBoundingClientRect().bottom - 2);
  await settle();
  // Held at the bottom edge: each frame scrolls the list and mounts the rows it brings in.
  await measure(bench, "draglist.10k.autoscroll.held", () => {}, { iterations: 40 });
  if (scroller.scrollTop < 200) throw new Error(`the held drag didn't auto-scroll (scrollTop ${scroller.scrollTop})`);
  mouse(window, "mouseup", 0, 0);
  m.dispose();
});
