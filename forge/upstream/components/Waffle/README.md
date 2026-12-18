Waffle chart. **Aliases:** cell grid, square pie, usage grid.

```jsx
<Waffle total={200000} format={v => (v/1000).toFixed(1) + "k"} segments={[
  { id: "sys", label: "System prompt", value: 12400, color: "oklch(0.72 0.1 200)" },
  { id: "msg", label: "Messages", value: 86000, color: "oklch(0.72 0.12 290)" }]} />
```

Cells always add up exactly (largest remainder). Space past the segments is shown as empty sockets and a "Free" row. Hover links cells ↔ legend.
