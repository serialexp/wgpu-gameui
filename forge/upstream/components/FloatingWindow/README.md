Non-modal tool window that floats over the viewport — use for tool-specific operations the user tunes while watching the scene (recolor masks, brush settings, bake options). Use `Modal` instead only when the scene must be blocked.

```jsx
<div style={{ position: "relative", height: 480 }}>
  <FloatingWindow title="Generate Recolor Mask" x={40} y={24} width={264} onClose={close}
    meta="560 of 145,893 px"
    footer={<><Button onClick={close}>Cancel</Button><Button variant="primary">Apply</Button></>}>
    <FieldLabel>Target source color</FieldLabel>
    <ColorPicker value={hsv} onChange={setHsv} />
    <Slider label="Perceptual threshold" value={t} onChange={setT} />
    <Checkbox checked label="Preview matches" />
  </FloatingWindow>
</div>
```

- **Two kinds — never mix them up visually.** `kind="operation"` (default): one-off task with a footer; glass sheet, plain bright title; never docks. `kind="panel"`: a torn-off dock tab; opaque dock surface, title drawn as a tab chip with a ⠿ grip, grab cursor. If it docks, it must look like a tab.
- Position is relative to the nearest positioned ancestor; dragging is clamped so the title bar never leaves it.
- Title bar: `▾/▸` disclosure (or double-click) shades the window; `×` only when `onClose` is set.
- `active={false}` for windows behind the front one — title dims to `--ink-body-2`, shadow lightens. Call `onFocus` to raise.
- Live drag deepens the shadow and lights the title bar's top edge in accent; resize grip glows `--accent-grip`.
- Footer is the status-gradient strip shared with `Modal`: meta readout left, keys right (primary last).
- Z-order `--z-window` (45): above docks and sticky bars, below menu sheets (50) and tooltips (60).
- Title Case titles, no trailing ellipsis. Body copy is sentence case; state consequences plainly (*Apply replaces the current recolor map.*).
- **Docking:** panel windows (no footer) can dock into any `DockPanel` — see `ui_kits/level-editor/Docking.jsx` for the host protocol: DockPanel `onTabDragStart` tears tabs off into a window with `live`; the window's `onMove(p, e)` / `onDragEnd(p, e)` hit-test docks, which show `dropSlot` / `dropTarget`; set `docking` while a target is live, and raise the targeted dock's z-index above windows. `flush` + `onDock`/`dockGlyph` for panel content.
