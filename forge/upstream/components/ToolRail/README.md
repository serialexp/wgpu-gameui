Docked tool rail for editor viewports — chrome band on an edge, not a sunken well (use `Toolbar` for inline strips).

```jsx
<ToolRail value={tool} onChange={setTool} toggles={{ snap }} onToggle={(id, on) => setSnap(on)} tools={[
  { id: "select", glyph: "cursor", label: "Select", shortcut: "Q" },
  { id: "move", glyph: "arrows-out-cardinal", label: "Move", shortcut: "W" },
  { separator: true },
  { id: "snap", glyph: "grid-four", label: "Snap to grid", shortcut: "⇧G", toggle: true },
]} />
```

Place it as the first flex child beside the viewport. `edge` sets border, shadow direction and tooltip side.

Drag-to-dock: pass `onEdgeChange` and set the parent's `flexDirection` from the edge — the grip snaps the rail to the nearest side of its parent while dragging.

```jsx
const [edge, setEdge] = useState("left");
const flow = { left: "row", right: "row-reverse", top: "column", bottom: "column-reverse" }[edge];
<div style={{ display: "flex", flexDirection: flow }}>
  <ToolRail edge={edge} onEdgeChange={setEdge} … />
  <Viewport />
</div>
```
