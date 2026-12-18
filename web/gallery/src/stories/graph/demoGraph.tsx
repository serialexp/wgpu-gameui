// The node graph the graph stories share: upstream's card graph, a node library, and a large
// generated graph for the scale specimen.
import type { GraphEdge, GraphNodeData, GraphNodeTemplate, NodeGraph } from "@aeolun/forge-solid";

const e = (id: string, fn: string, fp: string, tn: string, tp: string): GraphEdge => ({
  id,
  from: { node: fn, port: fp },
  to: { node: tn, port: tp },
});

export const RAMP_PREVIEW = () => (
  <div style={{ position: "absolute", inset: "0", background: "linear-gradient(90deg, #1d1a17, #8c7a63 70%, #c2b096)" }} />
);

export function cardGraph(): NodeGraph {
  return {
    nodes: [
      { id: "val", title: "Value", category: "input", x: 0, y: 30, width: 140, outputs: [{ id: "v", label: "Value", type: "float" }] },
      {
        id: "img",
        title: "Image Texture",
        category: "texture",
        x: 0,
        y: 130,
        width: 150,
        collapsed: true,
        outputs: [{ id: "c", label: "Color", type: "color" }],
      },
      {
        id: "ramp",
        title: "Color Ramp",
        category: "color",
        x: 200,
        y: 0,
        previewHeight: 20,
        preview: RAMP_PREVIEW(),
        outputs: [
          { id: "c", label: "Color", type: "color" },
          { id: "a", label: "Alpha", type: "float" },
        ],
        inputs: [
          { id: "fac", label: "Fac", type: "float" },
          { id: "mode", label: "Mode", type: "string", field: "dropdown", value: "Ease", options: ["Linear", "Ease", "Constant"] },
        ],
      },
      {
        id: "mix",
        title: "Mix",
        category: "color",
        x: 430,
        y: 40,
        meta: "RGB",
        outputs: [{ id: "r", label: "Result", type: "color" }],
        inputs: [
          { id: "fac", label: "Factor", type: "float", field: "slider", value: 0.35 },
          { id: "a", label: "A", type: "color" },
          { id: "b", label: "B", type: "color", field: "color", value: "#2a2622" },
          { id: "n", label: "Scale", type: "vector" },
        ],
      },
    ],
    edges: [e("1", "val", "v", "ramp", "fac"), e("2", "ramp", "c", "mix", "a"), e("3", "img", "c", "mix", "n")],
  };
}

export const LIBRARY: GraphNodeTemplate[] = [
  { type: "value", title: "Value", category: "input", width: 140, outputs: [{ id: "v", label: "Value", type: "float" }] },
  { type: "time", title: "Time", category: "input", outputs: [{ id: "t", label: "Seconds", type: "float" }] },
  { type: "uv", title: "Texture Coordinate", category: "input", outputs: [{ id: "uv", label: "UV", type: "vector" }] },
  {
    type: "image",
    title: "Image Texture",
    category: "texture",
    inputs: [{ id: "uv", label: "Vector", type: "vector" }],
    outputs: [
      { id: "c", label: "Color", type: "color" },
      { id: "a", label: "Alpha", type: "float" },
    ],
  },
  {
    type: "noise",
    title: "Noise Texture",
    category: "texture",
    tags: ["perlin", "procedural"],
    inputs: [
      { id: "uv", label: "Vector", type: "vector" },
      { id: "scale", label: "Scale", type: "float", field: "number", value: 5 },
    ],
    outputs: [{ id: "f", label: "Fac", type: "float" }],
  },
  {
    type: "mix",
    title: "Mix",
    category: "color",
    inputs: [
      { id: "fac", label: "Factor", type: "float", field: "slider", value: 0.5 },
      { id: "a", label: "A", type: "color" },
      { id: "b", label: "B", type: "color" },
    ],
    outputs: [{ id: "r", label: "Result", type: "color" }],
  },
  {
    type: "math",
    title: "Math",
    category: "math",
    tags: ["add", "multiply"],
    inputs: [
      { id: "op", label: "Operation", type: "string", field: "dropdown", value: "Add", options: ["Add", "Multiply", "Power"] },
      { id: "a", label: "A", type: "float", field: "number", value: 0.5 },
      { id: "b", label: "B", type: "float", field: "number", value: 0.5 },
    ],
    outputs: [{ id: "v", label: "Value", type: "float" }],
  },
  {
    type: "clamp",
    title: "Clamp",
    category: "math",
    inputs: [{ id: "v", label: "Value", type: "float" }],
    outputs: [{ id: "r", label: "Result", type: "float" }],
  },
  {
    type: "bsdf",
    title: "Principled BSDF",
    category: "shader",
    inputs: [
      { id: "base", label: "Base Color", type: "color", field: "color", value: "#b0a490" },
      { id: "rough", label: "Roughness", type: "float", field: "slider", value: 0.5 },
      { id: "metal", label: "Metallic", type: "float", field: "slider", value: 0 },
    ],
    outputs: [{ id: "s", label: "BSDF", type: "shader" }],
  },
  {
    type: "out",
    title: "Material Output",
    category: "output",
    inputs: [{ id: "s", label: "Surface", type: "shader" }],
  },
  {
    type: "tick",
    title: "On Tick",
    category: "event",
    outputs: [
      { id: "x", type: "exec" },
      { id: "dt", label: "Delta", type: "float" },
    ],
  },
  {
    type: "branch",
    title: "Branch",
    category: "flow",
    inputs: [
      { id: "x", type: "exec" },
      { id: "c", label: "Condition", type: "bool", field: "checkbox", value: true },
    ],
    outputs: [
      { id: "t", label: "True", type: "exec" },
      { id: "f", label: "False", type: "exec" },
    ],
  },
];

/** `cols × rows` Math nodes in a grid, each wired from its left neighbour. */
export function bigGraph(cols: number, rows: number): NodeGraph {
  const nodes: GraphNodeData[] = [];
  const edges: GraphEdge[] = [];
  for (let r = 0; r < rows; r++)
    for (let c = 0; c < cols; c++) {
      const id = `n${r}_${c}`;
      nodes.push({
        id,
        title: `Math ${r * cols + c}`,
        category: c % 3 === 0 ? "math" : c % 3 === 1 ? "vector" : "color",
        x: c * 220,
        y: r * 140,
        inputs: [
          { id: "a", label: "A", type: "float", field: "number", value: (r + c) % 7 },
          { id: "b", label: "B", type: "float", field: "number", value: 0.5 },
        ],
        outputs: [{ id: "v", label: "Value", type: "float" }],
      });
      if (c > 0) edges.push(e(`e${r}_${c}`, `n${r}_${c - 1}`, "v", id, "a"));
    }
  return { nodes, edges };
}
