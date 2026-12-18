# @aeolun/forge-solid

Forge, the wgpu-gameui design system, as SolidJS components: a port of the
Forge DS JSX (`forge/upstream/`, snapshot 1797569150-6948), one `.tsx` per
upstream `.jsx` at the same relative path. The package ships source; consumers
compile it with their Solid transform. The design, the themes and how to
consume it are in `docs/design/forge-web.md`.

## Conventions every port shares

- **Props follow the upstream `.d.ts`.** React types become Solid ones
  (`JSX.Element` for `ReactNode`), and `ref` props are ref callbacks
  (`MenuSheet`'s `sheetRef`).
- **`style` props take React-form objects** (camelCase or kebab-case, bare
  numbers given `px` as React does), merged last through `sx()`, so upstream's
  style objects and a consumer's `style` read the same.
- **Event handlers read their props when they run.** Solid binds a handler
  once, so where upstream swaps handlers per render (`onClick={disabled ?
  undefined : onClick}`), the port checks the prop inside one handler.
- **Fields with `value` are controlled, as in React.** Solid writes an
  input's `value` only when the prop changes, so an owner that keeps its
  value would leave typed text showing. Text inputs call
  `keepControlled(el, props.value)` after `onChange`, which puts the owner's
  value back; without `value` (or with `defaultValue`, read once) the field
  is uncontrolled. Upstream's `onChange` on a text field is `onInput` here.
- **Stopping a press uses a native listener** (`on:mousedown`). Solid
  delegates `onMouseDown` to the document, where `stopPropagation` comes too
  late for other document-level listeners (see MenuSheet below), so every
  port that stops a press does it on the element, as React effectively does.
  The same goes for a stopped key (`Modal`'s Escape) and for handlers a
  component takes to layer on another (`Sheet`'s `onKeyDown`/`onMouseDown`).
- **What upstream redoes per render is observed instead.** Solid doesn't
  re-run a component, so `ScrollArea` re-measures on a MutationObserver over
  its content and a ResizeObserver on the scroller, where upstream's effect
  re-runs whenever its children change.
- **A token a port publishes inline is a token.** `ScrollArea` sets
  `--scroll-gutter` on its scroller for the rows inside to read;
  `lint:ports` counts such quoted `"--name":` style keys as defined.
- **A component's own keyframes stay with the component.** `StatusDot`
  adds its `forge-dot-breathe` keyframes and reduced-motion rule to the
  document once, on first mount, as upstream does; the token sheets carry
  only the system's shared loops (`--motion-spin`, `-shimmer`, `-pulse`).
- **An element ref inside a `Show` is a signal.** A ref kept in a `let` isn't
  reactive, so an effect that runs before the `Show` mounts never sees it;
  `setCanvas`/`canvasEl()` in BarChart and ScatterPlot is the pattern.
- **What runs once per item reads memos.** `cx(i)` runs per bar, so the
  gutter and slot it reads are `createMemo`s rather than functions that
  re-spread the ticks on each call.
- **Data passed in JSX is built outside it.** `bars={bars(n)}` is a getter
  Solid re-evaluates on every read of the prop; stories and tests build
  large data once and pass the value.
- **Scale is part of the port** (`docs/design/forge-web.md`, "Performance").
  Long lists mount only the rows in view; charts past a size paint into a
  canvas. Tests assert counts (mounted rows, elements, path commands,
  painted pixels), never durations.

## Deviations

Where a port behaves differently from upstream, a `// Deviation:` comment in
the source says why. The list:

- **`chrome/MenuSheet`: the sheet stops mousedown with a native listener.**
  Solid delegates `onMouseDown` to the document, where stopping propagation
  comes too late to keep the press from other document-level outside-press
  listeners; React's root listener stops it before they run.
- **`data/ListView`, `data/Tree`, `data/Table`, `data/DragList`,
  `data/AssetGrid`: virtualised.** Only the rows (AssetGrid: grid rows) in
  view of whatever scrolls them, plus a 240px overscan, are mounted
  (`foundation/virtual.ts`). Because most rows aren't in the DOM, rows carry
  positional ARIA: `listbox`/`option` and `tree`/`treeitem` with
  `aria-setsize`/`-posinset` (the tree also `aria-level`, `-expanded`),
  `table` rows with `aria-rowcount`/`-rowindex`, `list`/`listitem` for
  DragList and AssetGrid. ListView's arrow keys move over every row and
  scroll the selection into view. Each takes a `ref` that receives a
  `VirtualHandle` (`scrollToIndex`). Tree, Table, DragList and AssetGrid
  read their row height from a mounted row; ListView keeps upstream's
  22/34px rows.
- **`data/DragList`: dragging near an edge auto-scrolls** whatever scrolls
  the list (faster nearer the edge), since a virtualised list can't show
  every drop slot at once. Upstream's slot maths hard-codes a 23px row; the
  port measures it (`--h-drag-row`).
- **`data/BarChart`: canvas past `BAR_CANVAS_AT` (300) bars.** The bars and
  the overlay line paint into one canvas, edges on whole device pixels, in
  colours resolved from the same CSS and repainted on theme changes. With
  more bars than pixel columns, each column draws its tallest bar plus every
  running or clipped bar (`layerBars`; overlay points keep each column's
  lowest and highest, `layerPoints`). Hover copies a pre-painted dimmed
  layer and repaints one column. Up to 300 bars it is upstream's DOM.
- **`data/ScatterPlot`: canvas past `SCATTER_CANVAS_AT` (400) points,** and
  hover looks up a 10px grid (`createPointGrid`) instead of scanning every
  point. The hovered point is an element over the canvas.
- **`chrome/Console`, `chrome/UndoHistory`, `chrome/DockPanel`'s rows:
  virtualised** over the same `foundation/virtual.ts`. Console's rows are
  upstream's 19px (`CONSOLE_ROW`) plus the open row's detail, measured once it
  has layout; filtering and collapsing are one pass (`consoleRows`) per change
  of the lines, levels or query, and following the tail sets the scroller to
  its end, which moves the window with it. Console's `role="log"` has no item
  role, so its rows carry no positional ARIA. UndoHistory keeps upstream's 21px
  rows (`UNDO_ROW`), its options carry `aria-setsize`/`-posinset`, and the
  keys move over every step, scrolling the current one into view (so
  `aria-activedescendant` always names a mounted row). DockPanel reads its row
  height from a mounted row.
- **`chrome/StatusBar`, `windows/FloatingWindow`: native mousedown
  listeners** stop a press on an open zone or its drop-up, and on a title-bar
  key or the resize grip, as MenuSheet's does (see above): the zone's press
  must not reach the window's outside-press listener, and a title key's must
  start neither a drag nor the window's `onFocus`.

## Additions

Exports upstream doesn't have, each small and used by the ports:

- `isIconName(glyph)`: whether `renderGlyph` would draw `glyph` as a
  Phosphor icon.
- `toneStyle(tone, pressed, hovered)`: `Key`'s face colours, for composites
  that draw a key face themselves.
- `wellStyle`, `FIELD_H` (upstream's `forms/wellStyle.js`, exported for
  composites that draw a well) and `keepControlled` (see above).
- `normOption(option)`: Dropdown's and ComboBox's option normaliser (upstream
  has a copy in each file).
- `pagerCells(page, count)`: the Pager's strip as data (upstream computes it
  inline), so the window is testable on its own.
- `data-scroll-thumb` on ScrollArea's thumb, for tests and tools to find it.
- From the Data group: the virtualisation helpers (`createVirtualWindow`,
  `VirtualWindow`, `VirtualHandle`, `createRowHeight`, `scrollParent`,
  `rowAt`, `uniformOffsets`); `chartKit` (upstream's shared chart bits plus
  `resolveColour` and `watchTheme` for canvas colours); `createPointGrid`,
  `BAR_CANVAS_AT`, `SCATTER_CANVAS_AT`, `layerBars`, `layerPoints`, `Geo`;
  `gridColumns` (AssetGrid's auto-fill column count); `hueOf`, `initials`
  (Thumb); `allot` (Waffle's cell split); DragList's `moveTo`, `dropSlot`,
  `edgeStep`, `DRAG_EDGE`, `DRAG_SPEED`.
- From the Chrome group: `consoleRows` (Console's filter and collapse as
  data), `CONSOLE_ROW`, `UNDO_ROW`, `isStatusZone` (StatusBar's zone-object
  test), `nearestEdge` (ToolRail's drag-to-dock rule: the parent's edge
  whose diagonal zone holds the pointer).
- `data-*` hooks for tests and tools: `data-vrow` (a virtualised row),
  `data-lv-scroll` (ListView's scroller), `data-bar`, `data-chart-hit`,
  `data-chart-canvas`, `data-point`, `data-drag-slot`, `data-uh` (an
  UndoHistory row's index) and `data-uh-cut` (its redo cut),
  `data-resize-grip` (FloatingWindow's corner).
- The `*Props` interfaces, and `KeyTone`, `IconWeight`, `MenuItem`,
  `ToolbarTool`, `RadioOption`, `SearchScope`, `NormalOption`,
  `WellOptions`, `StatusTone`, `PagerCell`, `SegmentedTab`, `SpanTab`,
  `DocumentTab`, `BadgeTone`, `BannerTone`, `StatusDotTone`, `ToastTone`,
  `TooltipSide`, `ListItem`, `TreeNode`, `TableColumn`, `TableRow`,
  `DragItem`, `AssetItem`, `LineSeries`, `Bar`, `BarSeries`, `BarOverlay`,
  `ScatterPoint`, `WaffleSegment`, `PointGrid`, `ConsoleLevel`, `ConsoleLine`,
  `ConsoleRow`, `DockTab`, `DockRow`, `MenuBarMenu`, `StatusZone`,
  `StatusToggle`, `StatusStackPart`, `StatusDetailRow`, `RailEdge`,
  `RailTool`, `UndoStep`: upstream's inline prop
  types, named.
