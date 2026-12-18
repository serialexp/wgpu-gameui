A connection, as an SVG group — render inside an `<svg>` sharing the nodes' coordinate space.

```jsx
<svg style={{ position: "absolute", overflow: "visible" }}>
  <GraphWire id="e1" x1={200} y1={60} x2={320} y2={120} type="float" toType="color" />
</svg>
```

- 2px stroke in the source type colour over a dark under-stroke; exec 2.5px. A conversion fades to the target colour.
- idle wires sit at 82%; hot (hovered / end node selected) goes full and +0.75px; selected adds an accent halo; draft and refused are dashed.
