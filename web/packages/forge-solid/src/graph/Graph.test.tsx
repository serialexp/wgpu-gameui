// The Graph group in jsdom: geometry, type rules, NodeSearch's list and keys, and NodeCanvas's
// selection, editing and keyboard. jsdom has no layout, so NodeCanvas mounts every node here (no
// view to cull against) and wiring by pointer (elementFromPoint) is in Graph.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { GraphNode, type GraphNodeData } from "./GraphNode.tsx";
import type { GraphPortType } from "./GraphPort.tsx";
import {
  compatible,
  connectedPorts,
  FIELD_ROW,
  type GraphEdge,
  HEADER,
  layoutNode,
  type NodeGraph,
  PAD_B,
  PAD_T,
  REROUTE,
  ROW,
  rerouteType,
  typeReroutes,
  wirePath,
} from "./graphGeometry.ts";
import { NodeCanvas } from "./NodeCanvas.tsx";
import { type GraphNodeTemplate, matchPort, NodeSearch } from "./NodeSearch.tsx";

const mix = (): GraphNodeData => ({
  id: "mix",
  title: "Mix",
  category: "math",
  x: 0,
  y: 0,
  outputs: [{ id: "out", label: "Result", type: "float" }],
  inputs: [
    { id: "a", label: "A", type: "float", field: "number", value: 0.5 },
    { id: "b", label: "B", type: "float", field: "slider", value: 0.25 },
    { id: "mode", label: "Mode", type: "int", field: "dropdown", options: ["Add", "Mul"], value: "Add" },
    { id: "clamp", label: "Clamp", type: "bool", field: "checkbox", value: true },
    { id: "tint", label: "Tint", type: "color", field: "color", value: "#ff0000" },
    { id: "plain", label: "Plain", type: "vector" },
  ],
});

describe("graph geometry", () => {
  test("compatible: exec only with exec, any with anything, the conversion table otherwise", () => {
    expect(compatible("exec", "exec")).toBe(true);
    expect(compatible("exec", "any")).toBe(false);
    expect(compatible("any", "exec")).toBe(false);
    expect(compatible("float", "any")).toBe(true);
    expect(compatible("any", "texture")).toBe(true);
    expect(compatible("float", "color")).toBe(true);
    expect(compatible("color", "float")).toBe(true);
    expect(compatible("color", "int")).toBe(false);
    expect(compatible("texture", "color")).toBe(true);
    expect(compatible("color", "texture")).toBe(false);
    expect(compatible("shader", "shader")).toBe(true);
  });

  test("layoutNode stacks outputs, preview and inputs; unwired fields take their field height", () => {
    const n = { ...mix(), preview: "p", previewHeight: 40 };
    const L = layoutNode(n);
    let y = HEADER + PAD_T;
    expect(L.rows[0]).toMatchObject({ side: "out", y, h: ROW, field: false });
    expect(L.ports["out:out"]).toEqual({ x: 176, y: y + ROW / 2 });
    y += ROW;
    expect(L.previewY).toBe(y + 3);
    y += 40 + 7;
    const heights = [FIELD_ROW.number, FIELD_ROW.slider, FIELD_ROW.dropdown, FIELD_ROW.checkbox, FIELD_ROW.color, ROW];
    L.rows.slice(1).forEach((r, i) => {
      expect(r.y).toBe(y);
      expect(r.h).toBe(heights[i]);
      y += heights[i];
    });
    // A slider's port sits on its label line, not the row's middle.
    expect(L.ports["in:b"].y).toBe(L.rows[2].y + 11);
    expect(L.h).toBe(y + PAD_B);
  });

  test("a wired field input is a plain row; collapsed nodes put every port on the header", () => {
    const n = mix();
    const L = layoutNode(n, connectedPorts([{ id: "e", from: { node: "x", port: "o" }, to: { node: "mix", port: "b" } }]));
    const b = L.rows.find((r) => r.port.id === "b");
    expect(b).toMatchObject({ field: false, h: ROW });
    expect(L.ports["in:b"].y).toBe((b?.y ?? 0) + ROW / 2);
    const C = layoutNode({ ...n, collapsed: true });
    expect(C.h).toBe(HEADER);
    expect(C.rows).toEqual([]);
    expect(C.ports["in:a"]).toEqual({ x: 0, y: HEADER / 2 });
    expect(C.ports["out:out"]).toEqual({ x: 176, y: HEADER / 2 });
    const R = layoutNode({ id: "r", kind: "reroute", x: 0, y: 0 });
    expect([R.w, R.h]).toEqual([REROUTE.w, REROUTE.h]);
  });

  test("wirePath bows out by at least 36px", () => {
    expect(wirePath(0, 0, 10, 20)).toBe("M0 0 C36 0 -26 20 10 20");
    expect(wirePath(0, 0, 200, 0)).toBe("M0 0 C100 0 100 0 200 0");
  });

  /** Upstream's walk: Array.find per hop, a seen set against cycles. */
  function naiveRerouteType(g: NodeGraph, id: string, seen: Record<string, boolean> = {}): GraphPortType {
    if (seen[id]) return "any";
    seen[id] = true;
    const e = g.edges.find((x) => x.to.node === id);
    if (!e) return "any";
    const n = g.nodes.find((x) => x.id === e.from.node);
    if (!n) return "any";
    if (n.kind === "reroute") return naiveRerouteType(g, n.id, seen);
    const p = (n.outputs || []).find((x) => x.id === e.from.port);
    return p ? p.type : "any";
  }

  test("reroutes inherit their feed's type through chains; unfed and cyclic chains are any", () => {
    const g: NodeGraph = {
      nodes: [
        { id: "src", x: 0, y: 0, outputs: [{ id: "o", type: "color" }] },
        { id: "r1", kind: "reroute", x: 0, y: 0 },
        { id: "r2", kind: "reroute", x: 0, y: 0 },
        { id: "lone", kind: "reroute", x: 0, y: 0 },
        { id: "c1", kind: "reroute", x: 0, y: 0 },
        { id: "c2", kind: "reroute", x: 0, y: 0 },
      ],
      edges: [
        { id: "a", from: { node: "src", port: "o" }, to: { node: "r1", port: "in" } },
        { id: "b", from: { node: "r1", port: "out" }, to: { node: "r2", port: "in" } },
        { id: "c", from: { node: "c1", port: "out" }, to: { node: "c2", port: "in" } },
        { id: "d", from: { node: "c2", port: "out" }, to: { node: "c1", port: "in" } },
      ],
    };
    expect(rerouteType(g, "r2")).toBe("color");
    expect(rerouteType(g, "lone")).toBe("any");
    expect(rerouteType(g, "c1")).toBe("any");
    const t = typeReroutes(g);
    const byId = new Map(t.nodes.map((n) => [n.id, n]));
    expect(byId.get("r1")?.outputs).toEqual([{ id: "out", type: "color" }]);
    expect(byId.get("r2")?.inputs).toEqual([{ id: "in", type: "color" }]);
    expect(byId.get("src")).toBe(g.nodes[0]);
    // A graph without reroutes comes back as is.
    const plain = { nodes: [g.nodes[0]], edges: [] };
    expect(typeReroutes(plain)).toBe(plain);
  });

  test("typeReroutes agrees with upstream's walk on random reroute forests with cycles", () => {
    let s = 12345;
    const rnd = () => ((s = (s * 16807) % 2147483647) / 2147483647);
    const types: GraphPortType[] = ["float", "int", "color", "vector", "texture"];
    for (let trial = 0; trial < 40; trial++) {
      const nodes: GraphNodeData[] = [];
      const edges: GraphEdge[] = [];
      for (let i = 0; i < 6; i++) nodes.push({ id: `s${i}`, x: 0, y: 0, outputs: [{ id: "o", type: types[i % types.length] }] });
      for (let i = 0; i < 30; i++) nodes.push({ id: `r${i}`, kind: "reroute", x: 0, y: 0 });
      for (let i = 0; i < 30; i++) {
        if (rnd() < 0.15) continue;
        const from = rnd() < 0.3 ? `s${Math.floor(rnd() * 6)}` : `r${Math.floor(rnd() * 30)}`;
        edges.push({ id: `e${i}`, from: { node: from, port: from[0] === "s" ? (rnd() < 0.9 ? "o" : "gone") : "out" }, to: { node: `r${i}`, port: "in" } });
      }
      const g = { nodes, edges };
      const t = typeReroutes(g);
      for (const n of t.nodes) if (n.kind === "reroute") expect(n.outputs?.[0].type, `trial ${trial} ${n.id}`).toBe(naiveRerouteType(g, n.id));
    }
  });
});

describe("GraphNode", () => {
  test("renders one inline editor per unwired field and labels the rest", () => {
    const r = render(() => <GraphNode node={mix()} />);
    expect(r.container.querySelectorAll("[data-field]").length).toBe(5);
    expect(r.getByText("Result")).toBeTruthy();
    expect(r.getByText("Plain")).toBeTruthy();
    // Ports carry what NodeCanvas hit-tests.
    const port = r.container.querySelector('[data-port-id="mode"]');
    expect(port?.getAttribute("data-side")).toBe("in");
    expect(port?.getAttribute("data-type")).toBe("int");
    expect(port?.getAttribute("data-node")).toBe("mix");
  });

  test("the collapse toggle reports the flip and its mousedown does not start a node drag", () => {
    const onToggle = vi.fn();
    const onDown = vi.fn();
    const r = render(() => <GraphNode node={mix()} onToggleCollapse={onToggle} onMouseDown={onDown} />);
    const t = r.getByTitle("Collapse");
    fireEvent.mouseDown(t);
    fireEvent.click(t);
    expect(onToggle).toHaveBeenCalledWith(true);
    expect(onDown).not.toHaveBeenCalled();
    fireEvent.mouseDown(r.getByText("Mix"));
    expect(onDown).toHaveBeenCalledTimes(1);
  });

  test("collapsed: no rows, one stub port per side", () => {
    const r = render(() => <GraphNode node={{ ...mix(), collapsed: true }} />);
    expect(r.container.querySelectorAll("[data-row]").length).toBe(0);
    expect(r.container.querySelectorAll("[data-side]").length).toBe(2);
    expect(r.getByTitle("Expand")).toBeTruthy();
  });

  test("a new node object with the same rows keeps every row element (a field mid-drag survives)", () => {
    const [n, setN] = createSignal(mix());
    const r = render(() => <GraphNode node={n()} />);
    const before = [...r.container.querySelectorAll("[data-row]")];
    const editor = r.container.querySelector("[data-field] input");
    setN({ ...n(), x: 50, inputs: n().inputs?.map((p) => (p.id === "a" ? { ...p, value: 0.75 } : p)) });
    const after = [...r.container.querySelectorAll("[data-row]")];
    expect(after.length).toBe(before.length);
    after.forEach((el, i) => expect(el).toBe(before[i]));
    expect(r.container.querySelector("[data-field] input")).toBe(editor);
  });

  test("a reroute is a dot whose type comes from its outputs", () => {
    const r = render(() => <GraphNode node={{ id: "r", kind: "reroute", x: 3, y: 4, outputs: [{ id: "out", type: "color" }] }} />);
    expect(r.getByTitle("Reroute · color")).toBeTruthy();
  });
});

const LIB: GraphNodeTemplate[] = [
  { type: "add", title: "Add", category: "math", inputs: [{ id: "a", type: "float" }, { id: "b", type: "float" }], outputs: [{ id: "o", type: "float" }] },
  { type: "mul", title: "Multiply", category: "math", tags: ["times"], inputs: [{ id: "a", type: "float" }], outputs: [{ id: "o", type: "float" }] },
  { type: "tex", title: "Sample Texture", category: "texture", inputs: [{ id: "uv", label: "UV", type: "vector" }], outputs: [{ id: "c", label: "Colour", type: "color" }] },
  { type: "tint", title: "Tint", category: "color", inputs: [{ id: "x", type: "float" }, { id: "c", label: "Colour", type: "color" }], outputs: [{ id: "o", type: "color" }] },
  { type: "out", title: "Output", category: "output", inputs: [{ id: "s", type: "shader" }] },
];

describe("NodeSearch", () => {
  test("matchPort picks the exact type first, then any compatible port; incompatible is refused", () => {
    expect(matchPort(LIB[3], { side: "out", type: "color" })).toEqual({ ok: true, port: "c", label: "Colour", type: "color" });
    expect(matchPort(LIB[3], { side: "out", type: "int" })).toMatchObject({ ok: true, port: "x" });
    expect(matchPort(LIB[4], { side: "out", type: "float" })).toEqual({ ok: false });
    expect(matchPort(LIB[2], { side: "in", type: "vector" })).toMatchObject({ ok: true, port: "c" });
    expect(matchPort(LIB[0], null)).toEqual({ ok: true, port: null });
    expect(matchPort({ type: "r", kind: "reroute" }, { side: "out", type: "float" })).toEqual({ ok: true, port: "in", type: "float" });
  });

  test("a short list shows whole, grouped, with no search field; Enter picks the active row", () => {
    const onPick = vi.fn();
    const r = render(() => <NodeSearch library={LIB} onPick={onPick} />);
    expect(r.container.querySelector("input")).toBeNull();
    expect([...r.container.querySelectorAll("[data-vhead]")].map((h) => h.textContent)).toEqual(["Math", "Texture", "Color", "Output"]);
    const box = r.container.firstElementChild as HTMLElement;
    fireEvent.keyDown(box, { key: "ArrowDown" });
    fireEvent.keyDown(box, { key: "ArrowDown" });
    fireEvent.keyDown(box, { key: "Enter" });
    expect(onPick).toHaveBeenCalledWith(LIB[2], null);
  });

  test("with a wire in hand it lists only nodes that take it and names the landing port", () => {
    const onPick = vi.fn();
    const r = render(() => <NodeSearch library={LIB} from={{ side: "out", type: "color" }} onPick={onPick} />);
    const rows = [...r.container.querySelectorAll("[data-vrow]")].map((x) => x.textContent);
    expect(rows.length).toBe(4); // Add, Multiply (float takes colour), Sample Texture (vector), Tint
    expect(r.queryByText("Output")).toBeNull();
    fireEvent.click(r.getByText("Tint"));
    expect(onPick).toHaveBeenCalledWith(LIB[3], "c");
  });

  test("a long list gets a search field that filters and ranks: prefix, word, substring, tags", () => {
    const lib = [...LIB, ...Array.from({ length: 20 }, (_, i) => ({ type: `n${i}`, title: `Node ${i}`, category: "flow" as const }))];
    const r = render(() => <NodeSearch library={lib} />);
    const input = r.container.querySelector("input") as HTMLInputElement;
    expect(input.placeholder).toBe("Search 25 nodes…");
    fireEvent.input(input, { target: { value: "t" } });
    const titles = () => [...r.container.querySelectorAll("[data-vrow]")].map((x) => x.textContent ?? "");
    // "Tint" starts with t, "Sample Texture" has a word that does, "Multiply" and "Output" contain it.
    const t4 = titles().slice(0, 4);
    ["Tint", "Sample Texture", "Multiply", "Output"].forEach((t, i) => expect(t4[i].startsWith(t)).toBe(true));
    expect(r.container.querySelectorAll("[data-vhead]").length).toBe(0);
    fireEvent.input(input, { target: { value: "times" } });
    expect(r.container.querySelectorAll("[data-vrow]").length).toBe(1);
  });

  test("Escape, Tab and an outside mousedown close it; a mousedown inside does not", () => {
    const onClose = vi.fn();
    const r = render(() => <NodeSearch library={LIB} onClose={onClose} />);
    const box = r.container.firstElementChild as HTMLElement;
    fireEvent.mouseDown(box);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.keyDown(box, { key: "Escape" });
    fireEvent.keyDown(box, { key: "Tab" });
    fireEvent.mouseDown(document.body);
    expect(onClose).toHaveBeenCalledTimes(3);
  });

  test("3000 templates mount a window of rows", () => {
    const lib = Array.from({ length: 3000 }, (_, i) => ({ type: `n${i}`, title: `Node ${i}`, category: "math" as const }));
    const r = render(() => <NodeSearch library={lib} />);
    const mounted = r.container.querySelectorAll("[data-vrow]").length;
    expect(mounted).toBeGreaterThan(10);
    expect(mounted).toBeLessThan(60);
  });

  test("keys reach past the mounted window", () => {
    const lib = Array.from({ length: 300 }, (_, i) => ({ type: `n${i}`, title: `Node ${i}`, category: "math" as const }));
    const onPick = vi.fn();
    const r = render(() => <NodeSearch library={lib} onPick={onPick} />);
    const box = r.container.firstElementChild as HTMLElement;
    for (let i = 0; i < 305; i++) fireEvent.keyDown(box, { key: "ArrowDown" });
    fireEvent.keyDown(box, { key: "Enter" });
    expect(onPick).toHaveBeenCalledWith(lib[299], null);
  });
});

const tpl = (id: string, x: number, y: number, extra: Partial<GraphNodeData> = {}): GraphNodeData => ({
  id,
  title: id.toUpperCase(),
  x,
  y,
  inputs: [{ id: "i", type: "float" }],
  outputs: [{ id: "o", type: "float" }],
  ...extra,
});
const edge = (id: string, a: string, b: string, ap = "o", bp = "i"): GraphEdge => ({ id, from: { node: a, port: ap }, to: { node: b, port: bp } });

function canvas(g: NodeGraph, extra: { library?: GraphNodeTemplate[] } = {}) {
  const onGraph = vi.fn();
  const onSel = vi.fn();
  const r = render(() => (
    <NodeCanvas defaultGraph={g} onGraphChange={onGraph} onSelectionChange={onSel} library={extra.library} style={{ width: "800px", height: "500px" }} />
  ));
  const root = r.container.querySelector("[data-node-canvas]") as HTMLElement;
  const node = (id: string) => r.container.querySelector(`[data-node-id="${id}"]`) as HTMLElement;
  const last = () => onGraph.mock.calls[onGraph.mock.calls.length - 1][0] as NodeGraph;
  return { r, root, node, onGraph, onSel, last };
}

describe("NodeCanvas", () => {
  const g3 = (): NodeGraph => ({ nodes: [tpl("a", 0, 0), tpl("b", 300, 0), tpl("c", 600, 0)], edges: [edge("ab", "a", "b"), edge("bc", "b", "c")] });

  test("click selects, shift adds, ctrl toggles, Escape clears, Ctrl+A takes all", () => {
    const { root, node, onSel } = canvas(g3());
    fireEvent.mouseDown(node("a"), { button: 0 });
    fireEvent.mouseUp(window);
    expect(onSel).toHaveBeenLastCalledWith(["a"]);
    fireEvent.mouseDown(node("b"), { button: 0, shiftKey: true });
    fireEvent.mouseUp(window);
    expect(onSel).toHaveBeenLastCalledWith(["a", "b"]);
    fireEvent.mouseDown(node("a"), { button: 0, ctrlKey: true });
    expect(onSel).toHaveBeenLastCalledWith(["b"]);
    fireEvent.keyDown(root, { key: "Escape" });
    expect(onSel).toHaveBeenLastCalledWith([]);
    fireEvent.keyDown(root, { key: "a", ctrlKey: true });
    expect(onSel).toHaveBeenLastCalledWith(["a", "b", "c"]);
    // A click on empty canvas clears.
    fireEvent.mouseDown(root, { button: 0 });
    fireEvent.mouseUp(window);
    expect(onSel).toHaveBeenLastCalledWith([]);
  });

  test("dragging a node moves the selection and keeps the same node element", () => {
    const { node, last } = canvas(g3());
    const a0 = node("a");
    const row0 = a0.querySelector("[data-row]");
    fireEvent.mouseDown(a0, { button: 0, clientX: 10, clientY: 10 });
    fireEvent.mouseMove(window, { clientX: 40, clientY: 25 });
    fireEvent.mouseMove(window, { clientX: 60, clientY: 30 });
    fireEvent.mouseUp(window);
    const a = last().nodes.find((n) => n.id === "a");
    expect([a?.x, a?.y]).toEqual([50, 20]);
    expect(node("a")).toBe(a0);
    expect(node("a").querySelector("[data-row]")).toBe(row0);
    expect(node("a").style.left).toBe("50px");
  });

  test("Delete removes the selection and its wires; a selected wire alone when one is picked", () => {
    const { root, node, last, r } = canvas(g3());
    fireEvent.mouseDown(node("b"), { button: 0 });
    fireEvent.mouseUp(window);
    fireEvent.keyDown(root, { key: "Delete" });
    expect(last().nodes.map((n) => n.id)).toEqual(["a", "c"]);
    expect(last().edges).toEqual([]);
    expect(r.container.querySelector('[data-node-id="b"]')).toBeNull();
  });

  test("deleting a reroute heals the wire through it", () => {
    const g: NodeGraph = {
      nodes: [tpl("a", 0, 0), { id: "r", kind: "reroute", x: 200, y: 0 }, tpl("b", 300, 0), tpl("c", 300, 200)],
      edges: [edge("ar", "a", "r", "o", "in"), edge("rb", "r", "b", "out", "i"), edge("rc", "r", "c", "out", "i")],
    };
    const { root, node, last } = canvas(g);
    fireEvent.mouseDown(node("r"), { button: 0 });
    fireEvent.mouseUp(window);
    fireEvent.keyDown(root, { key: "Backspace" });
    expect(last().nodes.map((n) => n.id)).toEqual(["a", "b", "c"]);
    expect(last().edges).toEqual([
      { id: "rbh", from: { node: "a", port: "o" }, to: { node: "b", port: "i" } },
      { id: "rch", from: { node: "a", port: "o" }, to: { node: "c", port: "i" } },
    ]);
  });

  test("a reroute takes its type from what feeds it", () => {
    const g: NodeGraph = {
      nodes: [tpl("a", 0, 0, { outputs: [{ id: "o", type: "color" }] }), { id: "r", kind: "reroute", x: 200, y: 0 }],
      edges: [edge("ar", "a", "r", "o", "in")],
    };
    const { r } = canvas(g);
    expect(r.getByTitle("Reroute · color")).toBeTruthy();
  });

  test("collapse and field edits patch the node", () => {
    const g: NodeGraph = { nodes: [tpl("a", 0, 0, { inputs: [{ id: "on", label: "On", type: "bool", field: "checkbox", value: false }] })], edges: [] };
    const { r, last } = canvas(g);
    fireEvent.click(r.getByTitle("Collapse"));
    expect(last().nodes[0].collapsed).toBe(true);
    fireEvent.click(r.getByTitle("Expand"));
    expect(last().nodes[0].collapsed).toBe(false);
    fireEvent.click(r.getByText("On"));
    expect(last().nodes[0].inputs?.[0].value).toBe(true);
  });

  test("Tab opens add-node search; a pick adds the node selected at the search point", () => {
    const { root, r, last, onSel } = canvas(g3(), { library: LIB });
    fireEvent.keyDown(root, { key: "Tab" });
    fireEvent.click(r.getByText("Tint"));
    const added = last().nodes[3];
    expect(added.title).toBe("Tint");
    expect(added.inputs).toEqual(LIB[3].inputs);
    expect(added.inputs).not.toBe(LIB[3].inputs);
    expect(onSel).toHaveBeenLastCalledWith([added.id]);
    expect(r.queryByText("add node")).toBeNull();
  });

  test("without a library Tab and double-click open nothing", () => {
    const { root, r } = canvas(g3());
    fireEvent.keyDown(root, { key: "Tab" });
    fireEvent.dblClick(root);
    expect(r.queryByText("add node")).toBeNull();
  });

  test("a double-click on a wire inserts a reroute that splits it", () => {
    const { r, last } = canvas(g3());
    // The 12px hit path follows the drawn one.
    const hit = r.container.querySelector('[data-wire="ab"]')?.nextElementSibling;
    expect(hit).toBeTruthy();
    fireEvent.dblClick(hit as Element);
    const g = last();
    const rr = g.nodes.find((n) => n.kind === "reroute");
    expect(rr).toBeTruthy();
    expect(g.edges.map((e) => e.id).sort()).toEqual(["abi", "abo", "bc"]);
  });
});
