The node chrome NodeCanvas draws. Use directly only for static specimens or a custom host; otherwise let NodeCanvas render it.

```jsx
<div style={{ position: "relative", height: 200 }}>
  <GraphNode node={{ id: "n", title: "Noise Texture", category: "texture", x: 20, y: 20,
    outputs: [{ id: "fac", label: "Fac", type: "float", connected: true }],
    inputs: [{ id: "scale", label: "Scale", type: "float", field: "number", value: 5 }] }} selected primary />
</div>
```

- Order is fixed: header → outputs (right-aligned) → preview → inputs. Rows are 22px; inline fields grow them (number/dropdown 28, slider 36).
- Header tint = `--node-<category>` under a light/dark gloss; title carved, Title Case. `meta` is a short mono readout (`×3`, `RGB`), not a subtitle.
- Collapsed: header only; each side's ports merge into one stub so wires stay attached.
- Geometry is `layoutNode(node, connectedPorts(edges))` — never measure the DOM to place wires.
