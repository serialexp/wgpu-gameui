// Data at the sizes docs/design/forge-web.md ("Performance") budgets for, shared by the browser
// scale tests (which count what mounts) and the benchmarks in web/bench (which time it), so both
// work on the same shapes. Every generator is deterministic.

import type { ConsoleLine } from "./chrome/Console.tsx";
import type { Bar, BarSeries } from "./data/BarChart.tsx";
import type { DragItem } from "./data/DragList.tsx";
import type { ListItem } from "./data/ListView.tsx";
import type { ScatterPoint } from "./data/ScatterPlot.tsx";
import type { TableRow } from "./data/Table.tsx";
import type { TreeNode } from "./data/Tree.tsx";
import type { FileEntry } from "./dialogs/fileKit.tsx";
import type { GraphNodeData } from "./graph/GraphNode.tsx";
import type { GraphEdge, NodeGraph } from "./graph/graphGeometry.ts";
import type { HotkeyGroup } from "./palette/HotkeySheet.tsx";
import type { PaletteCommand } from "./palette/CommandPalette.tsx";
import type { ProfThread, ProfZone } from "./profiler/ZoneTimeline.tsx";
import type { TimelineTrack } from "./timeline/Timeline.tsx";

export { bigSchema } from "./settings/bigSchema.test-util.ts";

/** The row and point count the lists and charts are budgeted at. */
export const SCALE = 10_000;

/** `Item <i>` rows with ids `i<i>`. */
export const listItems = (n: number): ListItem[] => Array.from({ length: n }, (_, i) => ({ id: `i${i}`, label: `Item ${i}` }));

/** One open root holding `n - 1` leaves `Node <i>`: `n` rows in all. */
export const treeNodes = (n: number): TreeNode[] => [
  { id: "root", label: "Root", children: Array.from({ length: n - 1 }, (_, i) => ({ id: `n${i}`, label: `Node ${i}` })) },
];

/** Rows of a name and a size column. */
export const tableRows = (n: number): TableRow[] => Array.from({ length: n }, (_, i) => ({ id: `r${i}`, name: `row ${i}`, size: i }));

export const dragItems = (n: number): DragItem[] => Array.from({ length: n }, (_, i) => ({ id: `d${i}`, label: `Drag ${i}` }));

export const consoleLine = (i: number): ConsoleLine => ({ t: "12:00:00", level: "info", msg: `line ${i}` });
export const consoleLines = (n: number): ConsoleLine[] => Array.from({ length: n }, (_, i) => consoleLine(i));

/** A wavy series with a little deterministic noise; `phase` shifts it, for a data change. */
export const lineValues = (n: number, phase = 0): number[] =>
  Array.from({ length: n }, (_, i) => 50 + Math.sin((i + phase) / 40) * 40 + ((i * 7919) % 13));

/** Two-segment bars, the last one current; `shift` varies the heights, for a data change. */
export const bars = (n: number, shift = 0): Bar[] =>
  Array.from({ length: n }, (_, i) => ({ label: `b${i}`, segments: [10 + ((i + shift) % 7), 5 + (i % 3)], current: i === n - 1 }));

export const barSeries: BarSeries[] = [
  { name: "in", colour: "oklch(0.68 0.1 200)" },
  { name: "out", colour: "oklch(0.68 0.1 80)", estimated: true },
];

/** Points on a 100-column lattice, every 17th flagged; `shift` moves them, for a data change. */
export const scatterPoints = (n: number, shift = 0): ScatterPoint[] =>
  Array.from({ length: n }, (_, i) => ({ x: (i % 100) / 99, y: 10 + ((i * 37 + shift) % 90), flagged: i % 17 === 0 }));

/** A flat folder of `tile_00000.lvl` … files. */
export const fileEntries = (n: number): FileEntry[] =>
  Array.from({ length: n }, (_, i) => ({ name: `tile_${String(i).padStart(5, "0")}.lvl`, kind: "file", size: 1000 + i, modified: 0 }));

/** `Command <i>`, fifty to a group. */
export const paletteCommands = (n: number): PaletteCommand[] =>
  Array.from({ length: n }, (_, i) => ({ id: `c${i}`, label: `Command ${i}`, group: `Group ${Math.floor(i / 50)}` }));

/** `total` bindings, forty to a group, every fifth unbound. */
export function hotkeyGroups(total: number): HotkeyGroup[] {
  const groups: HotkeyGroup[] = [];
  for (let i = 0; i < total; i++) {
    if (i % 40 === 0) groups.push({ title: `Group ${i / 40}`, items: [] });
    groups[groups.length - 1].items.push({ id: `k${i}`, label: `Action ${i}`, keys: i % 5 === 4 ? [] : ["Ctrl", String.fromCharCode(65 + (i % 26))] });
  }
  return groups;
}

/** `n` lines from `f`, joined with newlines. */
export const codeLines = (n: number, f: (i: number) => string): string => Array.from({ length: n }, (_, i) => f(i)).join("\n");

/** A `cols` × `rows` grid of nodes 260 × 200 px apart, each row a chain of wires. */
export function graphGrid(cols: number, rows: number): NodeGraph {
  const nodes: GraphNodeData[] = [];
  const edges: GraphEdge[] = [];
  for (let r = 0; r < rows; r++)
    for (let c = 0; c < cols; c++) {
      const id = `n${r}_${c}`;
      nodes.push({ id, title: id, x: c * 260, y: r * 200, inputs: [{ id: "i", type: "float" }], outputs: [{ id: "o", type: "float" }] });
      if (c) edges.push({ id: `e${id}`, from: { node: `n${r}_${c - 1}`, port: "o" }, to: { node: id, port: "i" } });
    }
  return { nodes, edges };
}

/** Two threads: a long outer zone per 16 ms frame with `per` children, back to back. */
export function profCapture(frames: number, per: number) {
  const fr: { start: number; end: number }[] = [];
  const main: ProfZone[] = [];
  const work: ProfZone[] = [];
  for (let f = 0; f < frames; f++) {
    const s = f * 16;
    fr.push({ start: s, end: s + 16 });
    main.push({ name: "GameLoop::tick", start: s, end: s + 15, depth: 0, src: "loop.rs:1" });
    for (let i = 0; i < per; i++) main.push({ name: `child ${i % 7}`, start: s + (i * 15) / per, end: s + ((i + 0.8) * 15) / per, depth: 1 });
    work.push({ name: "Job", start: s + 2, end: s + 9, depth: 0 });
  }
  const threads: ProfThread[] = [
    { id: "main", name: "Main", zones: main },
    { id: "w", name: "Worker", zones: work },
  ];
  return { frames: fr, threads, zones: main.length + work.length };
}

/** `bones` groups of ten channels, each channel keyed every `step` frames up to `length`. */
export function timelineRig(bones: number, length: number, step: number): TimelineTrack[] {
  const out: TimelineTrack[] = [];
  for (let b = 0; b < bones; b++) {
    out.push({ id: `b${b}`, label: `Bone ${b}`, group: true });
    for (let c = 0; c < 10; c++) {
      const keys = [];
      for (let t = 0; t <= length; t += step) keys.push({ t });
      out.push({ id: `b${b}.${c}`, label: `ch ${c}`, depth: 1, keys });
    }
  }
  return out;
}
