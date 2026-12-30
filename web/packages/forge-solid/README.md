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
- **Stopping an event at a surface uses `stopAtSurface` in a delegated
  handler.** Where upstream stops a press or key on a surface (a Modal's
  sheet, MenuSheet, StatusBar's zones and drop-ups, SearchField's scope,
  FloatingWindow's title keys and grip, FileDialog, Modal's Escape), the port
  calls `stopAtSurface(e)` from the surface's delegated `onMouseDown` /
  `onKeyDown`. Solid runs delegated handlers at the document, innermost
  first, so every control inside (a Key's press, a Slider's drag, an input's
  Escape) has the event first; the stop then ends Solid's walk before outer
  delegated handlers (a backdrop, a title bar's drag) and keeps the event
  from window listeners and later document listeners, as React's root
  listener does. Never stop on a surface with a native `on:` listener: it
  runs before every delegated handler inside and swallows them (a Key in a
  Modal never pressed until 2026-12-18; `foundation/surfaces.test.tsx`). A
  native stop is fine only on a leaf with no handlers inside it
  (DocumentTabs' ×, FileDialog's new-folder input).
- **What upstream redoes per render is observed instead.** Solid doesn't
  re-run a component, so `ScrollArea` re-measures on a MutationObserver over
  its content and a ResizeObserver on the scroller, where upstream's effect
  re-runs whenever its children change.
- **A token a port publishes inline is a token.** `ScrollArea` sets
  `--scroll-gutter` on its scroller for the rows inside to read;
  `lint:ports` counts such quoted `"--name":` style keys as defined.
- **A token upstream only ever reads with a fallback stays that way.**
  Composer's `--surface-well`, ListRow's `--warn-text` and TouchSheet's
  `--z-modal` are defined by no DS sheet; upstream writes them as
  `var(--x, fallback)`. `lint:ports` accepts exactly these
  (`UPSTREAM_FALLBACK_ONLY`), and only with their fallback.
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
- **A prop a handler reads is never an inline ternary over reads.** Solid
  compiles `onClose={live() ? props.a : props.b}` (a ternary whose branches
  are themselves reads) into a getter that builds a memo on every read. A
  handler reads it outside any root, so each event left a memo subscribed to
  `live` (ProgressDialog's Esc did, until 2026-12-18: 100 presses, 100 memos
  re-run on every write). Hoist the choice into a function and pass its call
  (`onClose={dismiss()}`), which compiles to a plain getter. A ternary
  between arrow functions or plain identifiers (`step() ? onBack :
  undefined`) and `props.a && f` build no memo. The same holds for an app
  passing props to the package.
- **Scale is part of the port** (`docs/design/forge-web.md`, "Performance").
  Long lists mount only the rows in view; charts past a size paint into a
  canvas. Tests assert counts (mounted rows, elements, path commands,
  painted pixels), never durations.

## Deviations

Where a port behaves differently from upstream, a `// Deviation:` comment in
the source says why. The list:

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
  of the levels or query, and an append (a new `lines` array that starts with
  the old one's lines) reads only the lines appended: rows, level counts and
  offsets are extended, not rebuilt. Following the tail sets the scroller to
  its end on the next animation frame (before it paints) rather than in the
  render, so a burst of appends lays the log out and scrolls it once, which
  moves the window with it. Console's `role="log"` has no item
  role, so its rows carry no positional ARIA. UndoHistory keeps upstream's 21px
  rows (`UNDO_ROW`), its options carry `aria-setsize`/`-posinset`, and the
  keys move over every step, scrolling the current one into view (so
  `aria-activedescendant` always names a mounted row). DockPanel reads its row
  height from a mounted row.
- **`dialogs/FileDialog`: the listing is virtualised.** List rows are
  upstream's 22px; the grid mounts every tile up to `GRID_ALL` (300) as
  upstream lays it out, and past that reserves two label lines per tile (so
  the rows are one height) and mounts by grid row, its columns measured
  (`fileGridColumns`). Filtering and sorting run once per change of folder,
  filter, types or sort, with one shared collator. `fs` is called in a
  tracking scope (upstream calls it per render): back it with a signal or
  store and the listing follows it. The arrows and type-ahead bring the
  selection into view in both views, and the grid steps by its real column
  count (upstream: a 92px estimate). Keys typed into the new-folder name stay
  in it (upstream let Backspace go up a folder and letters jump the
  selection). Escape and presses stop at the surface (`stopAtSurface`).
- **`dialogs/ProgressDialog`: the log appends.** A log that grew past the
  lines shown appends one block holding the new lines; anything else
  rewrites it, in blocks of `LOG_BLOCK` (500) lines. Every block is
  `content-visibility: auto`, so only the blocks in view are laid out and
  painted (the text stays in the document): a 10 000-line log opens in about
  2.6 ms of main thread instead of about 20. Upstream sets the whole joined
  text per render, and even appending text to the one `<pre>` re-lays out the
  whole history (3.2 s for 100 lines onto 10 000; about 2.5 ms as blocks). The
  log follows its tail when it was at the tail before the new lines arrived,
  kept from its scroll events, and scrolls there on the next animation frame
  (before paint), so a burst lays it out once. `steps` and `log` are
  read through memos, since an inline `steps={…map()}` is a new array per
  read and the step lookups compare by identity.

- **`mobile/Composer`: the textarea grows by its text, not its padding.**
  Upstream sets a content-box textarea's height to its `scrollHeight`,
  which includes the 22px of vertical padding, so one line drew 66px and
  the six-line cap held five. The port subtracts the padding: one line is
  44px, the cap is six 22px lines.
- **`mobile/TouchSheet`: `layout="auto"` measures the border box.** Upstream
  compares its ResizeObserver's `contentRect` width with 600px; the form
  card it switches to is narrower, so between 600 and 631px the sheet
  flipped between layouts on every frame ("ResizeObserver loop" warnings).
  The port observes and compares the border box, which doesn't change with
  the layout.
- **`mobile/SplitView` keeps one tree** (not a behaviour change). Upstream
  returns a different tree per width, and React keeps the master's state
  across the switch because both trees start with the same `div`s. The port
  renders one tree whose styles follow the width, so the master (and an
  input in it) is never remounted either.
- **`keys/FilterChip`: never shrinks** (`flex-shrink: 0`). Upstream's
  `min-width: var(--hit-min)` replaces a flex item's automatic minimum (its
  content), so in a row narrower than its chips each one squeezed to 44px
  with its label spilling over the next; a `ChipRail` showed it at phone
  width.
- **`settings/SettingRow`: `renderControl(s, value, set, fsOpts)` takes
  `value` as an accessor.** React re-renders the control with each value;
  Solid would rebuild it and a text setting would lose focus on every
  keystroke. The control is built once per setting and reads the accessor.
- **`settings/SettingList` keys rows by `id`** and calls `renderRow` /
  `renderEditor` once per entry (again only when its index changes), with a
  live view of the item: a property read on it tracks the current item with
  that id. Apps replace an item per keystroke; React edits the editor in
  place, and Solid would otherwise remount it and drop the field's focus.
- **`settings/SettingsPanel`: a custom page's `content` runs once each time
  the page is shown**, not per render; its context has live getters
  (`values`, `query`, `onChange`) to read reactively. Search results are
  keyed by tab/page and rows by their setting, so typing into a result row or
  narrowing the query keeps the rows that stay. A page's sections and the
  search results are **windowed**: headers, rows and custom result bodies form
  one flat list of rows measured as they mount (`createMeasuredOffsets`), and
  only those near the view are mounted (13–14 at any size; a search matching
  all 2 000 settings mounted every row in ~430 ms). The row holding focus
  stays mounted while scrolled away, and rows are mounted by
  `createOrderedRows`, which never moves a row that stays, so an edit in
  progress keeps its focus.
- **`sidebar/DockStack` and `DockSection`: sections register through
  `DockStackContext`** instead of being cloned with `collapsed`, `first` and
  `onToggle` (Solid components can't be cloned). Inside a stack a section
  renders its own flex wrapper (by weight) and keeps its weight and collapsed
  state there; the stack orders the registered wrappers and puts a Splitter
  between each growing pair. Outside a stack a section renders as upstream,
  driven by its own props.
- **`palette/CommandPalette`: the list is windowed**, headers and commands
  flattened into one row list (header height measured from a mounted header,
  rows `--h-menu-row`); every header has upstream's first-header padding and
  the later ones a 4px top margin, which looks like upstream's 9px. Options
  carry `aria-setsize`/`-posinset` over the commands (headers excluded). Keys
  scroll the active row in with `scrollToIndex`, and moving onto a group's
  first item also reveals its header (upstream scrolls 22px above any row).
  Hovering doesn't scroll.
- **`palette/HotkeySheet` mounts only the rows in view.** A windowed list can't
  flow through CSS columns, so the columns are computed
  (`foundation/columns.ts`): the same groups in the same places, but
  positioned. The browser's find-in-page sees only the mounted rows; the
  sheet's own filter covers them all. Rows are `listitem`s with their place in
  the whole group.
- **`chrome/DockPanel`: a `DockTab`'s `label` is any element**, not only a
  string, so SettingsPanel's tabs can carry the dirty dot.
- **`media/VideoPlayer`: the player ignores a key a control inside already
  took** (one whose default it prevented). Upstream's player acted on it as
  well: Space on the focused play key toggled twice (the key presses on
  keyup, the player on keydown), so it never toggled, and ←/→ on a focused
  seek bar seeked 10 s. M and F on the volume bar still reach the player.
- **`media/useMedia`: the simulated download's interval stops** once the
  clip is buffered (and starts again when a new `duration` needs filling).
  Upstream's fires every 100 ms, writing nothing, for the player's life.
  The clock is a store, so a `timeupdate` repaints only what reads `time`
  (not a behaviour change).
- **`code/*`: a `CodeDoc` holds the text** (not a behaviour change). Upstream
  tokenizes and splits the whole source on every render; a `CodeDoc` keeps
  the lines, their offsets and per-line tokens with the scanner state each
  line ends in, and an edit re-splits and re-tokenizes only what it touched
  (until a line starts in the state it started in before, at most
  `EAGER_LINES`). Lines it didn't change keep their token arrays, so their
  rows aren't repainted. Completion's word index is built on first use and
  kept up to date the same way; it gives upstream's first-occurrence order.
- **`code/CodeView` chunks past 512 lines**: chunks of 64 lines, and only
  the chunks near the view (600px either way, an IntersectionObserver on
  whatever scrolls the listing), those holding the selection's ends, and
  those holding a marked or the current line render highlighted rows. The
  others are one plain block of numbers and text in the variable ink under
  `content-visibility: auto` (a row per line with `wrap`), so the whole text
  is still in the document for selection, copy and find-in-page. Up to 512
  lines every row is highlighted, as upstream. A chunked listing takes its
  width from the longest line (`ch`).
- **`code/CodeEditor` mounts only the rows the box shows** (plus 12 either
  way), absolutely placed over a wrapper as tall as every line and as wide
  as the longest one (`ch`); the textarea still holds the whole text, as
  upstream. A row's diagnostics are compared by value, so a keystroke
  repaints only the rows it changed.
- **`code/CodeEditor` asks before it opens a very large text**: one past
  `LARGE_CHARS` (5 000 000 characters) or `LARGE_LINES` (150 000) shows its
  size and an "Open anyway" key in place of the editor. Only a text the editor
  is given is asked about, not one that grows past a limit by typing or
  pasting. The answer holds until a text within the limits comes in.
- **`code/*`: a line past `LONG_LINE` (10 000 characters) isn't highlighted**,
  as every token is an element; it is drawn in plain pieces. The lines after it still are, in the state it
  leaves them.
- **`code/CodeEditor` re-measures the character width** when the probe
  resizes (a theme or density switch changes `--text-body`). Upstream
  measured it once, so after switching from Forge to Overlay the hover
  missed the squiggles and the completion popup sat at the wrong column.
- **`hud/HoverRef`: a card's `body` may be a function**, called when the
  card opens. Nesting runs through Solid's owner tree, so a nested
  `HoverRef` has to be created inside the open card; JSX written inline in
  `card` or `content` is, but a card object built ahead of time needs its
  body as a function. Upstream's `content` already took a function.
  `content` and `card` are read only while the card is open (upstream
  builds the body on every render, open or not), so a closed term costs one
  span (not a behaviour change).
- **`graph/NodeCanvas` mounts what the view shows.** Nodes are keyed by id,
  so moving one (a new node object every mousemove) updates it in place, and
  a node's layout is reused while its shape and connected fields are the
  same. Port positions and pins come from maps (upstream's `Array.find` per
  wire end is O(E·N) a render). Nodes and wires outside the view, plus half
  a viewport each side, are not mounted; selected nodes always are, so a
  node being edited or moved never unmounts. While a wire is dragged, ports
  re-evaluate their state only when the port under the pointer changes; only
  the draft wire follows the pointer. The minimap draws its nodes on a canvas
  (upstream: a span per node); its viewport frame is still a span.
- **`graph/graphGeometry`'s `rerouteType`/`typeReroutes` index the graph
  once** and memoise chains, O(N + E); upstream's `Array.find` walk per hop
  is O(N·E) on every graph change. Same types (a test compares both on
  random forests with cycles).
- **`graph/GraphWire`'s double-click prop is `onDblClick`**, Solid's spelling
  of upstream's `onDoubleClick`.
- **`graph/NodeSearch`: the list is windowed**, as CommandPalette's is (a node
  library is the app's to grow). Headers and items are one flattened row
  list; a later header's 5px top margin stands in for upstream's 7px top
  padding (same look). The active row is kept in view with `scrollToIndex`,
  and moving onto a group's first item also reveals its header.
- **`profiler/FrameGraph`: one bar slot per visible column** (`<Index>`), so
  a new frame restyles the slots in place instead of moving every keyed bar.
  The summary's p99 is a selection (quickselect, O(n)), not a sort; average,
  worst and the over-budget count are one pass, so a selection over a long
  history stays cheap.
- **`profiler/ZoneTimeline` draws on two canvases.** Hover outline, selection
  and measure are on an overlay, so moving the pointer repaints only that
  layer (upstream repaints every zone per hover change). A merged run of
  sub-pixel zones skips ahead by binary search (`depthRuns`), so a zoomed-out
  depth costs O(pixels · log n), not O(zones in view), for the same pixels
  (a test compares it with upstream's loop). A zone's self time (tooltip)
  comes from prefix sums over the next depth. Tokens are re-read on a theme
  switch (`watchTheme`), so Forge ↔ Overlay repaints.
- **`timeline/Timeline` paints its lanes on one canvas** (upstream mounts an
  element per key). Rows are windowed and keyed by track id. The canvas covers
  the view and a margin, and is painted again only when a scroll uses the
  margin up. Runs of evenly spaced keys are stamped as strips. Below 1 px per
  frame, keys landing on the same pixel keep only the one upstream would
  show on top (the last, or the last selected). A press grabs the nearest key
  within 6 px, where upstream takes the last one that covers the pointer.
- **`timeline/Timeline` can be edited from the keyboard**, which upstream can't.
  ↑ ↓ choose a track; `,` and `.` then step through that track's keys; Enter
  selects the key at the playhead (with Shift, adds it); K adds a key; Alt+← →
  move the selected keys (Shift: by 10); Alt+↑ ↓ close and open a group;
  Escape clears. A live region says what each press did. A key pressed on a
  track's M or L switch is the switch's alone.
- **`timeline/Timeline` costs what an edit touches.** Marquee selection bisects the
  keys of the rows under the marquee (upstream tests every key of every row
  per mousemove); previous/next key bisect each track's sorted keys (upstream
  sorts every key time on each press); a key drag's bounds are one pass
  (upstream spreads the selection into `Math.min`, which overflows past
  ~100k keys). Rows are reused while
  their track and keys are, a group's summary is rebuilt only when a child's
  keys changed, and a drop applies the edit and the new selection in one
  batch, so an edit costs the rows it touched. Key arrays that arrive out of
  order are sorted (a copy) for display.

## Additions

Exports upstream doesn't have, each small and used by the ports:

- `stopAtSurface(e)`: end a delegated event at a surface, as React's
  `stopPropagation` would (see Conventions); for a host's own surfaces and
  `Sheet`'s `onMouseDown`/`onKeyDown`.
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
- `createMeasuredOffsets` (row offsets for rows whose height is only known
  once laid out: an estimate until a ResizeObserver measures each, keyed so a
  height survives scrolling away) and `createOrderedRows` (mounts one element
  per key in key order without ever moving a row that stays, so a focused row
  keeps its focus; Solid's list diff may take an element out and put it back),
  added for SettingsPanel's windowed body.
- From the Chrome group: `consoleRows` (Console's filter and collapse as
  data), `CONSOLE_ROW`, `UNDO_ROW`, `isStatusZone` (StatusBar's zone-object
  test), `nearestEdge` (ToolRail's drag-to-dock rule: the parent's edge
  whose diagonal zone holds the pointer).
- From the Dialogs group: fileKit (`FolderGlyph`, `FileGlyph`, `EntryIcon`,
  which upstream's `index.d.ts` exports, and `extOf`, `baseOf`, `isHidden`,
  `samePath`, `fmtSize`, `fmtDate`, `capStyle`), `fileGridColumns`,
  `GRID_ALL`.
- From the Mobile group: `fmtTokens` (Composer's context meter numbers,
  `118k`), `quotaHeat(used, pace)` (QuotaRow's warn and danger rule).
- From the Inspector, Settings, Sidebar and Palette groups: `paletteMatch`
  (CommandPalette's matcher), `hsvHex` and `Hsv` (ColorPicker's maths);
  `createRowHeight` takes an optional row selector (CommandPalette measures
  its headers with `[data-vhead]`).
- From the Editors group: `CurvePoint` and `GradientStop` (CurveEditor's and
  GradientRamp's inline types, named).
- From the Media group: `useMedia` and `fmtTime` (upstream's `useMedia.js`
  exports them; its `index.d.ts` does not), `MediaClock`, `MediaApi`,
  `MediaOptions`, `MediaState`.
- From the Code group: `codeGutter` and `paintTokens` (upstream's
  `CodeView.jsx` exports them; its `index.d.ts` does not), `synColor` and
  `tokenize` (upstream's `syntax.js`), and the document model: `CodeDoc`,
  `DocChange`, `EAGER_LINES`, `tokenizeLine` (one line from a `LineState`),
  `LINE_START`, `sameState`; types `CodeMarkStyle`, `CodeSquiggle`,
  `SyntaxCategory`, `SyntaxToken`, `LineState`.
- From the Viewport, HUD and Cursor groups: `placeMarker` (WorldMarker's
  clamp-to-edge placement as data), `itemAbbrev` and `itemCount` (ItemSlot's
  four-letter code and count text), `cursorHotspot(name)` (upstream has it
  only as `ForgeCursors.hotspot`); `project` (ViewGizmo's projection) and
  `cursorSvg`, `cursorUrl`, `cursorCss` are upstream's module exports that
  its `index.d.ts` leaves out.
- From the Graph, Profiler and Timeline groups: the `graphGeometry` module
  (`compatible`, `connectedPorts`, `layoutNode`, `wirePath`, `wireReach`,
  `rerouteType`, `typeReroutes`, `portColor`, `PORT_TYPES`, `NODE_W`,
  `HEADER`, `ROW`, `FIELD_ROW`, `PAD_T`, `PAD_B`, `REROUTE`; types
  `NodeGraph`, `GraphEdge`, `NodeLayout`, `NodeRow`), `matchPort` and
  `PortMatch` (NodeSearch's port filter), `GraphView`; `frameStats` and
  `FrameStats` (FrameGraph's summary as data), `depthRuns` and `DepthVisitor`
  (ZoneTimeline's merged-run walk), the `profKit` module (`fmtMs`,
  `frameTone`, `niceStep`, `zoneSlot`, `readTokens`, `ProfTokens`);
  `timecode(frame, fps)` (Timeline's `mm:ss:ff`).
- `data-*` hooks for tests and tools: `data-vrow` (a virtualised row),
  `data-lv-scroll` (ListView's scroller), `data-bar`, `data-chart-hit`,
  `data-chart-canvas`, `data-point`, `data-drag-slot`, `data-uh` (an
  UndoHistory row's index) and `data-uh-cut` (its redo cut),
  `data-resize-grip` (FloatingWindow's corner), `data-fd-rows` and
  `data-fd-cell` (FileDialog's listing and a cell's index in it),
  `data-context-fill` (Composer's meter fill), `data-grabber`
  (TouchSheet's bottom-layout grabber), `data-cp-sv` and `data-cp-hue`
  (ColorPicker's knobs), `data-dock-entry` and `data-dock-section-header`,
  `data-vhead` (a CommandPalette header), `data-hotkey-row` and
  `data-hotkey-group`, `data-curve-key`, `data-curve-fill`, `data-ramp-bar`,
  `data-ramp-stop`, `data-scrub-played`, `-buffered`, `-knob` and `-tip`
  (Scrubber's parts), `data-play-progress`, `data-audio-title`,
  `data-video-frame`, `data-video-time`, `data-code-row` (a line's index),
  `data-code-chunk` and `data-code-plain` (CodeView's chunks and their plain
  text), `data-code-completion` (an item's label), `data-code-tip`,
  `data-code-caret` (the Ln/Col readout), `data-gizmo-handle` (a
  TransformGizmo handle's name), `data-gizmo-ghost` (the move ghost) and
  `data-gizmo-wedge` (the rotate sector), `data-marker-stem` and
  `data-marker-arrow` (WorldMarker), `data-statbar-fill`; for the graph,
  `data-node-canvas`, `data-graph-world`, `data-graph-box`, `data-graph-ui`,
  `data-minimap`, `data-node-id` (a node), `data-port-id` with `data-node`,
  `data-side` and `data-type` (a port), `data-row`, `data-field`,
  `data-wire`, and `data-i` (a NodeSearch row); `data-fg-bar`, `-wash` and
  `-tip` (FrameGraph); `data-zt-base`, `-overlay` and `-tip`
  (ZoneTimeline); `data-track`, `data-tl-lane` (a track's lane),
  `data-tl-lanes` (the canvas over them), `data-tl-cell` (where the keyboard
  is), `data-tl-ruler`, `-tick`, `-frame`, `-range`, `-marker` and `-marquee`
  (Timeline).
- The `*Props` interfaces, and `KeyTone`, `IconWeight`, `MenuItem`,
  `ToolbarTool`, `RadioOption`, `SearchScope`, `NormalOption`,
  `WellOptions`, `StatusTone`, `PagerCell`, `SegmentedTab`, `SpanTab`,
  `DocumentTab`, `BadgeTone`, `BannerTone`, `StatusDotTone`, `ToastTone`,
  `TooltipSide`, `ListItem`, `TreeNode`, `TableColumn`, `TableRow`,
  `DragItem`, `AssetItem`, `LineSeries`, `Bar`, `BarSeries`, `BarOverlay`,
  `ScatterPoint`, `WaffleSegment`, `PointGrid`, `ConsoleLevel`, `ConsoleLine`,
  `ConsoleRow`, `DockTab`, `DockRow`, `MenuBarMenu`, `StatusZone`,
  `StatusToggle`, `StatusStackPart`, `StatusDetailRow`, `RailEdge`,
  `RailTool`, `UndoStep`, `FileEntry`, `FileListing`, `FilePlace`,
  `FileFavourite`, `FileConfirm`, `ProgressStep`, `ProgressState`,
  `AppBarAction`, `ChipRailItem`, `ListSectionFold`, `TabBarTab`,
  `ScreenPoint`, `TransformMode`, `ViewportStatsRow`, `Projected`,
  `HoverRefMeter`, `ItemSlotItem`, `StatBarTone`, `WorldMarkerTone`,
  `MarkerPlacement`: upstream's inline prop
  types, named.
