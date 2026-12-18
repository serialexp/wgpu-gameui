Dense selectable list. **Aliases:** list, list box, grouped list, session list.

```jsx
<ListView items={items} selected={sel} onSelect={setSel} onOpen={open} highlight={q} />
<ListView onExpand={toggle} items={[
  { id: "g1", kind: "header", label: "forge-editor", meta: "4", thumb: { name: "forge-editor" } },
  { id: "s1", label: "Fix gizmo snapping", meta: "2m" },
  { id: "g1-more", kind: "more", label: "12 older" }]} />
```

Group headers and "more" rows are click-to-expand, skipped by ↑/↓; the caller owns collapse state and rebuilds `items`. Zebra restarts per group. Virtualize in your implementation — looks the same. Custom meta must leave room via --scroll-gutter (ListView already does).
