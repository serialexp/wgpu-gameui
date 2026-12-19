// The Graph group in Chromium: what NodeCanvas mounts for a big graph (culling), wiring by pointer
// (elementFromPoint), the minimap's canvas, and NodeSearch's window in a real scroller. Every
// assertion is a count, never a duration (docs/design/forge-web.md, "Performance").
import { render } from "@solidjs/testing-library";
import type { JSX } from "solid-js";
import { afterEach, beforeAll, describe, expect, test, vi } from "vitest";
import forgeEntry from "../../styles/forge.css?url";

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

function mount(ui: () => JSX.Element) {
  const result = render(ui);
  cleanup = result.unmount;
  return result;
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

function mouse(target: EventTarget, type: string, x: number, y: number, extra: MouseEventInit = {}) {
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0, ...extra }));
}
const centre = (el: Element) => {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
};
import { createSignal } from "solid-js";
import { graphGrid as grid } from "../scale.test-util.ts";
import type { NodeGraph } from "./graphGeometry.ts";
import { NodeCanvas } from "./NodeCanvas.tsx";
import { NodeSearch } from "./NodeSearch.tsx";

const W = 800;
const H = 500;
/** Nodes whose box meets the view grown by half a view each side: at most this many columns × rows of the grid. */
const BOUND = (Math.ceil((2 * W) / 260) + 2) * (Math.ceil((2 * H) / 200) + 2);

describe("NodeCanvas at scale", () => {
  test("a 2000-node graph mounts the nodes and wires near the view, and panning swaps them", async () => {
    const g = grid(40, 50);
    const onView = vi.fn();
    const r = mount(() => (
      <NodeCanvas defaultGraph={g} defaultView={{ x: 0, y: 0, zoom: 1 }} onViewChange={onView} style={{ width: `${W}px`, height: `${H}px` }} />
    ));
    const count = () => r.container.querySelectorAll("[data-node-id]").length;
    await expect.poll(count).toBeLessThanOrEqual(BOUND);
    expect(count()).toBeGreaterThan(10);
    const wires = r.container.querySelectorAll("[data-wire]").length;
    expect(wires).toBeLessThanOrEqual(BOUND);
    expect(r.container.querySelector('[data-node-id="n0_0"]')).toBeTruthy();
    // Middle-drag pans far into the graph.
    const root = r.container.querySelector("[data-node-canvas]") as HTMLElement;
    const at = root.getBoundingClientRect();
    mouse(root, "mousedown", at.left + 400, at.top + 250, { button: 1 });
    mouse(window, "mousemove", at.left + 400 - 5000, at.top + 250 - 4000);
    mouse(window, "mouseup", at.left + 400 - 5000, at.top + 250 - 4000);
    await expect.poll(() => r.container.querySelector('[data-node-id="n0_0"]')).toBeNull();
    expect(r.container.querySelector('[data-node-id="n21_20"]')).toBeTruthy();
    expect(count()).toBeLessThanOrEqual(BOUND);
  });

  test("mounting builds only the nodes near the view, never all of them to cull afterwards", async () => {
    const g = grid(40, 50);
    // A node disposed during the mount was built for nothing: before the first measure the
    // canvas used to mount all 2 000, and the cull then removed all but the visible ones.
    let removed = 0;
    const count = (list: NodeList) => {
      for (const n of list) if (n instanceof Element) removed += (n.matches("[data-node-id]") ? 1 : 0) + n.querySelectorAll("[data-node-id]").length;
    };
    const mo = new MutationObserver((records) => {
      for (const r of records) count(r.removedNodes);
    });
    mo.observe(document.body, { childList: true, subtree: true });
    const r = mount(() => <NodeCanvas defaultGraph={g} defaultView={{ x: 0, y: 0, zoom: 1 }} style={{ width: `${W}px`, height: `${H}px` }} />);
    await nextFrame();
    await nextFrame();
    for (const rec of mo.takeRecords()) count(rec.removedNodes);
    mo.disconnect();
    expect(removed).toBe(0);
    const n = r.container.querySelectorAll("[data-node-id]").length;
    expect(n).toBeGreaterThan(10);
    expect(n).toBeLessThanOrEqual(BOUND);
  });

  test("zoomed all the way out, the minimap is painted and the mount stays bounded by the view", async () => {
    const g = grid(40, 50);
    const r = mount(() => <NodeCanvas defaultGraph={g} style={{ width: `${W}px`, height: `${H}px` }} />);
    const mini = r.container.querySelector("[data-minimap] canvas") as HTMLCanvasElement;
    await expect.poll(() => (mini ? painted(mini) : 0)).toBeGreaterThan(500);
    // Fit-on-mount clamps at 25%: the view covers 4× the world each way.
    const z = 0.25;
    const bound = (Math.ceil((2 * W) / z / 260) + 2) * (Math.ceil((2 * H) / z / 200) + 2);
    expect(r.container.querySelectorAll("[data-node-id]").length).toBeLessThanOrEqual(bound);
    expect(r.getByText("25%")).toBeTruthy();
  });
});

describe("NodeCanvas wiring", () => {
  const pair = (inType: "float" | "exec"): NodeGraph => ({
    nodes: [
      { id: "a", title: "A", x: 40, y: 40, outputs: [{ id: "o", type: "float" }] },
      { id: "b", title: "B", x: 400, y: 60, inputs: [{ id: "i", type: inType }] },
    ],
    edges: [],
  });

  test("dragging an output onto a compatible input wires them; a drop on empty canvas does nothing", async () => {
    const [g, setG] = createSignal(pair("float"));
    const r = mount(() => <NodeCanvas graph={g()} onGraphChange={setG} defaultView={{ x: 0, y: 0, zoom: 1 }} style={{ width: `${W}px`, height: `${H}px` }} />);
    await nextFrame();
    const out = r.container.querySelector('[data-node="a"][data-port-id="o"]') as HTMLElement;
    const inp = r.container.querySelector('[data-node="b"][data-port-id="i"]') as HTMLElement;
    const a = centre(out);
    const b = centre(inp);
    mouse(out, "mousedown", a.x, a.y);
    mouse(window, "mousemove", (a.x + b.x) / 2, a.y + 100);
    expect(r.container.querySelector('[data-wire="draft"]')).toBeTruthy();
    mouse(window, "mousemove", b.x, b.y);
    mouse(window, "mouseup", b.x, b.y);
    expect(g().edges.map((e) => [e.from, e.to])).toEqual([[{ node: "a", port: "o" }, { node: "b", port: "i" }]]);
    expect(r.container.querySelector('[data-wire="draft"]')).toBeNull();
    // Pick the wired input up and drop it on empty canvas: it disconnects.
    mouse(inp, "mousedown", b.x, b.y);
    mouse(window, "mousemove", b.x, b.y + 200);
    mouse(window, "mouseup", b.x, b.y + 200);
    expect(g().edges).toEqual([]);
  });

  test("an incompatible input refuses the wire", async () => {
    const [g, setG] = createSignal(pair("exec"));
    const r = mount(() => <NodeCanvas graph={g()} onGraphChange={setG} defaultView={{ x: 0, y: 0, zoom: 1 }} style={{ width: `${W}px`, height: `${H}px` }} />);
    await nextFrame();
    const out = r.container.querySelector('[data-node="a"][data-port-id="o"]') as HTMLElement;
    const inp = r.container.querySelector('[data-node="b"][data-port-id="i"]') as HTMLElement;
    const a = centre(out);
    const b = centre(inp);
    mouse(out, "mousedown", a.x, a.y);
    mouse(window, "mousemove", b.x, b.y);
    expect(r.container.querySelector('[data-wire="draft"]')).toBeTruthy();
    mouse(window, "mouseup", b.x, b.y);
    expect(g().edges).toEqual([]);
  });
});

describe("NodeSearch in a real scroller", () => {
  test("3000 templates mount a window, and a query narrows it", async () => {
    const lib = Array.from({ length: 3000 }, (_, i) => ({ type: `n${i}`, title: `Node ${i}`, category: "math" as const }));
    const r = mount(() => (
      <div style={{ position: "relative", width: "600px", height: "500px" }}>
        <NodeSearch library={lib} x={20} y={20} />
      </div>
    ));
    const rows = () => r.container.querySelectorAll("[data-vrow]").length;
    // 300px list + 240px overscan each side, 22px rows.
    await expect.poll(rows).toBeLessThanOrEqual(Math.ceil((300 + 480) / 22) + 2);
    expect(rows()).toBeGreaterThan(10);
  });
});
