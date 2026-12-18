Interactive node-graph editor surface — material/shader graphs, visual scripting, compositing pipelines. One component for all of them: domain lives in the data (port types + node categories), not the chrome.

```jsx
<NodeCanvas style={{ height: 480 }} graph={graph} onGraphChange={setGraph} selection={sel} onSelectionChange={setSel}
  overlay={<Breadcrumb items={["Materials", "Rock_Wet"]} />} />
```

- Data: `{ nodes: GraphNodeData[], edges: [{ id, from: { node, port }, to: { node, port } }] }`. Edges always run output → input.
- **Mouse:** wheel zooms at the cursor (25–200%) · middle-drag, Space+drag or Alt+drag pans · drag empty = box select (⇧ add, Ctrl toggle) · drag a node moves the selection · drag a port draws a wire · drag a wired input picks its wire up — drop on another input to re-plug, on empty canvas to disconnect · click a wire to pick it.
- **Keys** (canvas focused): F frame selection · Home frame all · Ctrl+A · Delete · Esc.
- **Wiring rules:** data inputs take one wire (a new one replaces it); outputs fan out; exec is the reverse (exec outputs single, exec inputs many). `compatible(out, in)` in `graphGeometry.js` holds implicit conversions — those wires fade between the two type colours. While a wire is in hand, legal targets stay lit and everything else dims to 30%; hovering an illegal port turns the wire dashed danger.
- Selection is cyan accent only — node edges, wire halo, minimap. No port type sits near the accent hue.
- Unwired inputs with a `field` edit inline; wiring hides the field (the wire owns the value). Edits flow back through `onGraphChange`, so an Inspector can show the same values.
- Minimap (bottom-right) and zoom HUD (bottom-left) are on by default; `overlay` is the top-left slot.
- **Reroutes:** `{ id, kind: "reroute", x, y }` — a dot on the wire that takes the colour of whatever feeds it (chains resolve through), accepts any type in, fans out. Double-click a wire to insert one; drag the dot to move; its in/out nubs show on hover for wiring. Deleting a reroute heals the wire through it.
- **Add-node search** (pass `library`): Tab or double-click empty canvas opens it at the cursor; dropping a new wire on empty canvas opens it filtered to nodes that accept the wire, and the pick lands plugged in. Short lists show whole; long ones get a search field. Dropping a *picked-up* wire on empty still disconnects. See NodeSearch.
- Frames and subgraphs are not built yet.
