# Forge on the web — Design

Status: in progress (Phases 0 and 1 done)
Owner: Bart
Last updated: 2026-12-18

## Implementation status

Tracking the gap between this design and what's on `main`. Tick items as they
land; move whole phases to Done once everything inside them is checked.

### Done

- [x] **Phase 0 — Upstream snapshot.** `forge/upstream/` holds 504 DS files at
  artifact version `1797569150-6948`, written by `pnpm snapshot:sync`
  (`web/scripts/snapshot-sync.ts`); `forge/README.md` has what it holds, the
  refresh procedure and the licences.
- [x] **Phase 0 — Snapshot integrity test.** `web/scripts/snapshot.test.ts` (vitest,
  `pnpm test` in `web/`) holds the tree to `SNAPSHOT.toml`: no file missing, extra
  or changed.
- [x] **Phase 0 — Shared manifest.** `pnpm manifest` writes `forge/manifest.json`:
  131 components in 22 categories, cross-checked both ways against `index.d.ts`,
  with five non-components excluded with reasons (`EXCLUDE` in
  `web/scripts/manifest-lib.ts`). `manifest.test.ts` fails when it is stale.
- [x] **Phase 0 — Rust gallery reads the manifest.** `FORGE_COMPONENTS` is gone; the
  gallery reads the manifest at compile time, sections claim ids (their own, plus
  `Flow::claim`), the index lists every DS category, and a full run writes
  `test_output/widget_gallery/coverage.json`. First count: 98 of 131 covered in
  wgpu. See "Manifest" for where this differs from the plan.
- [x] **Phase 1 — Pure seed helpers.** `ThemeSeeds::{scale_density, scale_text,
  scale_radius, seed_family, seed_color}` in `preset.rs`; `ThemeSeeds::apply` is
  built on them, and the existing preset tests pass unchanged.
- [x] **Phase 1 — CSS value rewriter.** `gameui_theme_css::value::Value` parses a
  custom-property value into verbatim text plus its colour literals (hex, `rgb()`/
  `rgba()` comma and space forms, `oklch()` with alpha and `var(--hue-*)` hue) and
  px lengths, wherever they sit (gradients, shadow lists, `color-mix()`). Its
  `map_colors`/`map_lengths` rewrite them, and printing keeps every unchanged part
  as the source wrote it. Unit tests cover each syntax.
- [x] **Phase 1 — Token map.** `forge/token-map.toml` gives all 438 DS tokens a
  disposition, with an Overlay override where Overlay differs.
  `gameui_theme_css::upstream` reads the snapshot's sheets in `styles.css`
  import order (`sheet` errors on a token in any scope but `:root`, Overlay or
  touch). `map::TokenMap::check` fails on an unmapped token, a mapped non-token
  and a disposition that doesn't fit the value it applies to. See "Token map,
  as built".
- [x] **Phase 1 — Parity test.** `gameui_theme_css::parity` compares every
  `rust` token with `Theme::forge()` and `Theme::overlay()`, slot by slot (±2/255,
  ±0.01 α, lengths exact). `forge/parity-allowlist.toml` holds 9 entries, each with
  its measured delta: Forge's accent and danger key insets (white 0.18 where the
  DS lights them at 0.5 and 0.3), and seven in Overlay (danger hover/pressed faces,
  `--ink-on-accent-key`, `--splitter`, `--warn-rule`). `--ink-on-accent-2` was
  an eighth until the Keys port showed it was a mapping mistake: the DS draws it
  on a solid accent plate beside `--ink-on-accent`, while Rust's Overlay selection
  is a wash with a light second ink, so under Overlay it is now `preserve`
  (the DS's dark `#4a463d`) as `--ink-on-accent` already was. It
  caught two mapping mistakes (Overlay's row and tall well shades are their own,
  so those tokens are `preserve` there) and one Rust bug: Overlay's chroma-free
  seeds greyed the keycap, which the DS keeps warm, so `Theme::overlay()` now sets
  `kbd_face_*` and `kbd_ink` itself.
- [x] **Phase 1 — `gameui-theme-css`.** `crates/theme-css` is also a binary:
  `gameui-theme-css forge|overlay`, `gameui-theme-css <preset.toml> --name <slug>`
  (CSS to stdout), and `--write-checked-in` (first `--write-builtins`), which
  writes `web/packages/forge-solid/themes/{forge,overlay}.css`. A test fails when the
  checked-in files are stale. Only `rust`, `family` and `length` tokens are
  written (`preserve` too, as the DS value); `derived` and `static` stay with the
  hand sheets. A preset's font goes in front of the DS stack.
- [x] **Phase 1 — Static sheets.** `--write-checked-in` also writes
  `styles/tokens.css` and `styles/base.css` from the hand sheets: generated
  tokens stripped per scope, Overlay's rules on `[data-theme-base="overlay"]`,
  every sheet in a cascade layer, and a `pointer: coarse` rule for `auto`
  density. Checked for staleness like the themes. See "Cascade, as built".
- [x] **Phase 1 — Cascade fixture.** `web/tests/cascade.browser.test.ts` (vitest
  browser mode, Playwright Chromium, the `browser` project of `pnpm test`) loads
  the generated sheets in two opposite orders and checks computed values:
  Forge at a bare root, a switch to Overlay (its `color-mix` family beating
  Forge's generated values), the `--accent` / `--glass-a` levers, an app's
  unlayered rule, touch beating every theme, `auto` density, a preset falling
  back to Forge, and scoped Overlay-in-Forge and Forge-in-Overlay roots with
  touch reaching them. A mutant with the density and Overlay layers demoted
  fails 8 of the 20 cases. The portal case needs `ThemeRoot`'s context, so it
  moved to the Phase 2 foundations item.
- [x] **Phase 2 — Package scaffold.** `web/packages/forge-solid`
  (`@aeolun/forge-solid`, private, `solid-js` peer) ships source: `.` resolves
  to `src/index.ts` under `solid`, `types` and `default`, beside explicit
  `themes/*.css`, `styles/tokens.css` and `base.css` entries. `pnpm test` runs
  three vitest projects: `node` (scripts), `dom` (jsdom +
  `@solidjs/testing-library`, `*.test.tsx`) and `browser` (Chromium,
  `*.browser.test.*`), under agent-ui's `NODE_ENV` guard; `pnpm tsc` checks
  the scripts and the package; `pnpm lint:ports` (and a test) flags
  `className`, `htmlFor`, `onDoubleClick` and `onChange` on native fields. The
  first content is the theme store (`src/foundation/theme.tsx`): `theme()`,
  `setTheme`, `density()`, `setDensity`, `setThemeRootElement`, `ThemeRoot`,
  and `ForgePortal`, which mounts in the nearest `ThemeRoot`. jsdom tests
  cover the attributes, slug checks and portal placement, and a browser test
  shows a portal inside a scoped Overlay root drawn in Overlay.
- [x] **Phase 2 — Foundations.** Assets and CSS entry points. `assets/fonts/` holds
  agent-ui's Plex subsets plus a new Mono 600 cut to the same 215 codepoints
  (six DS components set mono at 600 or 700; `assets/fonts/README.md` has the
  command), `assets/phosphor/` the snapshot's three weights. `forge.css`
  imports `fonts.css`, `icons.css`, `tokens.css` and both themes, and a browser
  test loads it through a `<link>` and checks every face loads and the tokens
  arrive. Cursors need no files: upstream's are data URIs in `tokens.css`.
  Also done: the theme store (see Package scaffold); `sx`
  (`foundation/sx.ts`, React DOM's hyphenation and unitless table, unit tests
  per rule and a browser check); the ports of upstream's shared helpers at
  their upstream paths: `layout/focus.ts` (`useFocusRing`, `ringStyle`,
  `isActivate`), `layout/placement.ts` (`useSheetPlacement`, browser-tested for
  flip, scroll, nudge and re-placement on resize) and `forms/useDrag.ts`
  (listener lifetime tested by counting moves). The CSS as strings for
  text-CSS consumers (see Consumers) is `src/generated/css.ts`, generated by
  `pnpm css-module` (`scripts/css-module-lib.ts`) and exported as
  `@aeolun/forge-solid/css`. A node test fails when it is stale and covers
  import inlining, data URIs and the outside-`assets/` error, and a browser test
  injects `forgeCss(base)` as one `<style>` and checks the fonts and themes.
- [x] **Phase 2 — Consumer smoke fixtures.** `web/fixtures/consumer-vite`
  (agent-ui's Vite 8 config) and `web/fixtures/consumer-esbuild` (Studio's
  esbuild config, `.css` as text), each linking the package with `link:` and
  installing as its own root from a committed lockfile. The `consumers`
  project of `pnpm test` (`fixtures/consumers.test.ts`, about 3 s) wipes,
  installs, builds, serves and renders each in Chromium (Vite also on its dev
  server). It checks one `solid-js` in the bundle (Vite's module ids,
  esbuild's metafile) and on the page: the portal in its `ThemeRoot`, an app
  signal switching a package `ThemeRoot` to Overlay, Plex and Phosphor
  loaded, a token cursor, and no console warning or failed request. It found
  that esbuild bundled two `solid-js` copies (the linked package resolves the
  one in `web/node_modules`), so the package ships `dedupeSolid()` (see
  Consumers); without it both esbuild checks fail.
- [x] **Phase 2 — Web gallery.** `web/gallery` (Vite, a workspace package;
  `pnpm gallery`): one section per manifest component, filed by category,
  showing the stories that claim it or "Not ported yet", a category nav with
  ported counts, a theme switch (Forge, Overlay, and the repository's presets:
  `gameui-theme-css --write-checked-in` writes `gallery/src/themes/<stem>.css`
  for each `presets/*.toml`, checked for staleness) and a density switch. See
  "Coverage index, as built". A browser test covers sections, stories (and a
  story that throws), both switches and the coverage page.
- [x] **Phase 2 — Coverage index.** `pnpm coverage` prints every manifest
  component with its wgpu and web state and both totals (first run: wgpu
  98/131, web 0/131), and the gallery's Coverage view shows the same table.
  The gates are tests: every story claims manifest ids, and every package
  export that is a manifest component has a story.
- [x] **Phase 3 — Keys** (Key, Button, IconKey, Icon, Keycap, FilterChip,
  SplitButton, Toolbar), with **chrome/MenuSheet** brought forward because
  SplitButton opens one. `src/keys/*.tsx` and `src/chrome/MenuSheet.tsx`, a
  story each under `gallery/src/stories/`, and jsdom tests of the keyboard and
  ARIA contract (Enter clicks; Space presses on keydown and clicks on keyup;
  focusable only with `onClick` unless asked; `aria-pressed` on held keys and
  chips; SplitButton's menu closing on pick, Escape and an outside press;
  MenuSheet's disabled rows never firing) and of props staying reactive.
  Checked in the gallery under Forge and Overlay. The package README lists the
  shared conventions and deviations (one so far: MenuSheet stops mousedown
  with a native listener, since Solid delegates `onMouseDown` to the document).
  `lint:ports` now also fails on a `var(--token)` no package sheet defines.
  The Overlay check found a token-map mistake (`--ink-on-accent-2`, see the
  parity test entry).
- [x] **Phase 3 — Completion gate.** `web/pending.json` lists the manifest ids
  without both a package export and a story, in manifest order, and
  `scripts/stories.test.ts` holds it to exactly that set: a port must remove
  its id, and an id can only come back by dropping an export or a story (or a
  snapshot refresh adding a component). 122 pending after Keys.
- [x] **Phase 3 — Forms** (Checkbox, ComboBox, Dropdown, FieldLabel,
  NumberField, ProgressBar, Radio, SearchField, Slider, Switch, TagInput,
  TextArea, TextField, VectorField), with `forms/wellStyle.ts`. jsdom tests
  cover each keyboard and pointer contract: Checkbox and Switch toggling,
  Radio's single Tab stop and wrapping arrows, NumberField's typed commit,
  clamp, Escape and ⇧ steps, Slider's keys and window drag, VectorField's
  scrub, Dropdown/ComboBox/SearchField opening, picking, disabled rows and
  closing, the ProgressBar sweep on fake timers. Text fields are controlled
  as React's are (`keepControlled`, a README convention), and presses are
  stopped with native `on:mousedown` listeners. Checked under Forge and
  Overlay, open states included. Upstream's keyboard gaps (Dropdown,
  ComboBox, TagInput, VectorField, ProgressBar) are kept and listed in
  `TODO.md`. 108 pending after Forms.
- [x] **Phase 3 — Layout** (Breadcrumb, DocumentTabs, Group, Modal, Pager, Panel,
  Popover, ScrollArea, SegmentedTabs, Separator, Sheet, SpanTabs, Splitter),
  with feedback/StatusIcon brought forward for Sheet and Modal. jsdom tests
  cover Sheet's Enter-to-submit, Modal's autofocus, Escape, backdrop and focus
  return, SpanTabs' roving keys (skipping disabled tabs, wrapping, Home/End),
  DocumentTabs' hover close, the Pager window (`pagerCells`, seven cells at
  any page) and Splitter's window drag; Chromium tests cover Modal's Tab trap
  (it filters by `offsetParent`) and ScrollArea's measuring, eased step keys,
  wheel, thumb drag, `--scroll-gutter` and fading bar. ScrollArea re-measures
  on a MutationObserver and a ResizeObserver where upstream re-runs an effect
  per render. `lint:ports` now counts tokens a port publishes inline
  (`--scroll-gutter`) as defined. Checked under Forge and Overlay, including
  the Modal trap in the gallery. 94 pending after Layout.
- [x] **Phase 3 — Feedback** (Badge, Banner, BusyDots, EmptyState, Placeholder,
  Skeleton, Spinner, StatusDot, Toast, Tooltip). jsdom tests cover Badge's
  caps rule (tones caps, hue chips not) and hue tinting, the BusyDots
  stagger, EmptyState's action, Placeholder's image and text forms (the short
  last bar, the hidden caption on `label=""`), StatusDot's breathing defaults
  and `pulse` override, the off socket, and its once-only keyframe sheet,
  Toast's optional body and close, and Tooltip's zero-delay hover, pinning and
  sides. StatusDot adds its `forge-dot-breathe` keyframes and reduced-motion
  rule to the document on first mount, as upstream does (they belong to it,
  not to the token sheets). Tooltip and Toast render in place, as upstream's
  do (see "Portals"). Checked under Forge and Overlay, every Tooltip side
  hovered. 84 pending after Feedback.
- [x] **Phase 3 — Data** (AssetGrid, BarChart, CountBubble, DragList, DropZone,
  LineChart, ListView, MiniMeter, ScatterPlot, Table, Thumb, Tree, Waffle),
  built to the "Performance" budget. ListView, Tree, Table, DragList and
  AssetGrid are virtualised over `foundation/virtual.ts` (prefix-sum row
  offsets, binary-searched window, 240px overscan, the scroll parent or the
  window as the view), carry positional ARIA, and take a `VirtualHandle` ref
  with `scrollToIndex`; ListView's keys move over unmounted rows, and DragList
  auto-scrolls its scroller near an edge mid-drag. LineChart keeps its
  per-column reduction and path strings in one memo, so a hover rebuilds no
  path. BarChart past 300 bars and ScatterPlot past 400 points paint into a
  canvas in colours resolved from the theme (repainted on a theme switch);
  BarChart keeps a full and a dimmed layer and repaints only the hovered
  column, ScatterPlot hovers through a 10px point grid. 42 jsdom tests (row
  windows by count, keyboard, ARIA, sort, select, Waffle's split, chartKit,
  the point grid against brute force, BarChart's layer reduction) and 8
  Chromium tests (scrolling to row 9 000, edge auto-scroll mid-drag, zero
  path rebuilds over 19 LineChart hovers, element counts and painted pixels
  for the canvas modes). Checked under Forge and Overlay with every story's
  hover and the drag. 71 pending after Data.
- [x] **Phase 3 — Chrome** (Console, ContextMenu, DockPanel, MenuBar, StatusBar,
  StatusDetail, ToolRail, UndoHistory; MenuSheet came with Keys) and
  **Windows** (FloatingWindow). Console, UndoHistory and DockPanel's rows are
  virtualised over `foundation/virtual.ts`: Console filters and collapses in
  one pass per change (`consoleRows`), sizes the open row's detail from its
  layout, and follows the tail by scrolling its scroller to the end;
  UndoHistory's keys move over every step and scroll the current one into
  view. StatusDetail's frame-time bars are bounded by the sheet's width and
  stay plain elements. ContextMenu, MenuBar's menus and StatusBar's drop-ups
  render in place, as upstream's do (see "Portals"). 28 jsdom tests (the
  collapse rule, chips, search, detail rows, empty states, the undo keys and
  ARIA, menu tracking and outside-press closing, drop-ups one at a time,
  StatusDetail's sections and rules, `nearestEdge`, the grip's live re-dock,
  dock tabs, slots and overlays, window shading and focus, row windows at
  10 000 by count) and 6 Chromium tests (Console at 10 000 lines keeps at
  most 44 rows mounted from the tail to the top and back, counting new lines
  while scrolled away; End over 10 000 undo steps lands on a mounted row in
  view; ContextMenu flips at a corner; a FloatingWindow drag clamps to its
  parent and its grip resizes to the minimum; the ToolRail grip re-docks).
  Checked under Forge and Overlay: menus opened and hovered across, a
  drop-up, a corner context menu, the rail dragged to the top, a window
  dragged and shaded, End on the 10 000-step history (21 rows mounted) and
  the 10 000-line log (23). 62 pending after Chrome and Windows.
- [x] **Phase 3 — Dialogs** (AlertDialog, ConfirmDialog, PromptDialog,
  ProgressDialog, FileDialog, and fileKit's glyphs and formatters).
  FileDialog's listing is virtualised over `foundation/virtual.ts`: list rows
  are upstream's fixed 22px; the grid mounts every tile up to `GRID_ALL` (300)
  and past that reserves two label lines per tile and mounts by grid row, with
  its column count measured (`fileGridColumns`). The listing is filtered and
  sorted once per change of folder, filter, types or sort (one shared
  `Intl.Collator`), `fs` is called in a tracking scope (so a store-backed fs
  shows a new folder), and the arrow keys and type-ahead bring the selection
  into view in both views. ProgressDialog's log appends a block per growth
  instead of rewriting the `<pre>`, and reads its `steps`/`log` props through
  memos (an inline `steps={…map()}` is a new array per read). Two upstream
  FileDialog bugs fixed: keys typed into the new-folder name reached the
  listing (Backspace went up a folder), and the grid stepped by a 92px column
  estimate. 32 jsdom tests (each dialog's focus, Esc and callbacks, the
  Progress status lines and layouts, a 10 000-line log growing by 100 with no
  node removed, FileDialog navigation, history, sort, chips, filter, hidden,
  path typing, new folder, Esc cascade, save/replace, folder mode, places,
  pins, recent, `fs` read once per folder, windows at 10 000 by count) and 5
  Chromium tests (the 10 000-entry list and grid mount their windows,
  type-ahead and arrows keep the selection in view, ↓ in the grid lands on the
  tile below, a hand scroll moves the window, 300 grid tiles all mount, a view
  switch re-windows). Checked under Forge and Overlay: every story, keys over
  the listing, a new folder made with Backspace typed in its name, the
  10 000-entry list and grid states (18 and 4–5 cells mounted). 57 pending
  after Dialogs.
- [x] **Fix — presses inside surfaces** (2026-12-18). The earlier groups
  stopped presses on surfaces with native `on:mousedown` listeners (Sheet and
  Modal, MenuSheet, StatusBar, SearchField, FloatingWindow, FileDialog), which
  run before Solid's delegated handlers and swallowed every press inside: a
  Key in a dialog never showed its press, a Slider in a Modal didn't drag, and
  an input's Escape in a Modal never ran. They now call `stopAtSurface` from
  delegated handlers, which run innermost first at the document and so stop
  where React's root listener did (README, "Stopping an event at a surface");
  `foundation/surfaces.test.tsx` holds both halves.
- [x] **Phase 3 — Mobile** (AppBar, TabBar, ListRow, ListSection, TouchSheet,
  Composer, SplitView, FormField, SaveBar, ChipRail, QuotaRow). None of them
  virtualises: ListSection and ListRow are composed by the app, which
  windows a long list itself (agent-ui's sessions list is the case to watch
  in Phase 4), and ChipRail and TabBar hold a handful of items. Two upstream
  bugs fixed as deviations: Composer's textarea grew by its padding (one
  line drew 66px, the cap held five lines), and TouchSheet's `layout="auto"`
  flipped between layouts at every frame between 600 and 631px. SplitView
  keeps one tree, so the master is never remounted, as React's
  reconciliation keeps it. Three tokens upstream reads only with a fallback
  (`--surface-well`, `--warn-text`, `--z-modal`) are allowed by `lint:ports`
  only with it. 31 jsdom tests (each component's roles, keys and callbacks:
  AppBar cells, ChipRail's All rules, Composer's send and stop, the fold
  row, QuotaRow's heat and meter, SaveBar, TabBar, TouchSheet's scrim,
  Escape and back) and 5 Chromium tests (SplitView's breakpoint keeping the
  same input and value, TouchSheet's auto layout at 562 and 400px and
  steady at 610px over 10 frames, ChipRail's edge fades, Composer's
  heights 44/88/154/154/44). Checked under Forge and Overlay and at a
  390px viewport: both sheets through their steps, Composer typing and
  sending, SplitView side by side and stacked, TabBar and ChipRail picks,
  SaveBar docking. 46 pending after Mobile.
- [x] **Fix — ProgressDialog's Esc leaked a memo per press** (`9db3837`):
  its `onClose` was an inline ternary over reads, which Solid turns into a
  getter building a memo per read, and Modal reads it in its Esc handler
  outside any root (README, "A prop a handler reads…").
- [x] **Fix — FilterChips shrank into each other** (`6b84f36`): upstream's
  `min-width: var(--hit-min)` lets a chip in a too-narrow flex row squeeze
  to 44px with its pill over the next; ChipRail at phone width showed it.

- [x] **Phase 3 — Inspector, Settings, Sidebar, Palette** (FileField,
  Inspector, PropertyGroup, PropertyRow; SettingField, SettingList,
  SettingRow, SettingSection, SettingStatus, SettingsPanel; DockSection,
  DockStack; CommandPalette, HotkeySheet), plus ColorPicker from Editors,
  which SettingRow's colour control needs. Solid can't do three things
  upstream leans on React for, each a README deviation: re-rendering a
  control per value (`renderControl` takes an accessor, so a text setting
  keeps focus), reconciling a replaced item in place (SettingList's live
  item), and cloning children (DockStack's sections register through
  context). CommandPalette is windowed over its headers and commands;
  HotkeySheet kept every row mounted in CSS columns (Phase 5 measured that as
  over a frame; windowed since, see Outstanding);
  SettingsPanel mounts its search results (the open question in
  `TODO.md`). 62 jsdom tests (Inspector 12, Settings 29, Sidebar 6, Palette
  15: each component's roles, keys and callbacks)
  and 5 Chromium tests (DockStack's splitter drag, ColorPicker's plane and
  hue drags, CommandPalette's 10 000-command keyboard walk keeping the
  active row and its header in view with under 60 rows mounted). Checked
  under Forge and Overlay: settings search, the palette's filter, Escape
  clearing then closing and reopening, HotkeySheet's filter and held Ctrl,
  a DockSection collapsing. 31 pending after these groups.

- [x] **Phase 3 — Editors, Media, Code** (CurveEditor, GradientRamp —
  `f12c4d5`; AudioPlayer, PlayButton, Scrubber, VideoPlayer — `483aa45`;
  CodeView, CodeEditor). CurveEditor and GradientRamp are pointer-only, as
  upstream (`TODO.md`). The media players share `useMedia`, whose clock is a
  store, so a real element's `timeupdate` repaints only the time, the seek
  bar and its ARIA (a Chromium test watches the mutations); the gallery's
  clips are 6 s ffmpeg test files (`gallery/public/media/`, 50 KB and
  12 KB). The code components share a `CodeDoc` (lines, offsets, per-line
  tokens with the scanner's end state, a lazy word index): an edit re-splits
  and re-tokenizes only what it touched, and unchanged lines keep their
  token arrays, so their rows aren't repainted. CodeView highlights every
  row up to 512 lines and past that only the 64-line chunks near the view,
  the rest plain text under `content-visibility: auto`; CodeEditor mounts
  only the rows its box shows over the full-text textarea. Fixed on the
  way: CodeEditor's character width now follows a theme switch (upstream
  measured it once, so hover missed squiggles under Overlay). 36 jsdom tests
  (the line scanner against upstream's whole-source tokenizer, fuzzed per
  language; CodeDoc against a fresh scan through random edits, with counted
  work at 100 000 lines; the components' rows, marks, chunks, diagnostics and
  status strip), 14 for media and 11 Chromium tests for code (the editing
  keys on a real textarea, completion, hover after a font change, and the
  100 000-line counts below) plus 5 for media and 3 for the editors.
  Checked under Forge and Overlay: curve and ramp drags, both players on
  real clips, completion, the diagnostic tip, and the 20 000- and
  100 000-line documents scrolled and typed into. 23 pending after these
  groups.
- [x] **Perf — SettingsPanel's body is windowed** (Bart's question timed out;
  option (a), the one that holds at any size). A page's sections and the
  search results are one flat list of headers, rows and custom result
  bodies whose heights are measured as they mount (`createMeasuredOffsets`:
  an estimate per kind until a ResizeObserver reads the row, applied on the
  next frame); only rows near the view are mounted. The focused row stays
  mounted while scrolled away, and rows are mounted by `createOrderedRows`,
  which only removes and inserts (Solid's list diff took the focused row out
  and put it back, which blurs it). A broad search at 2 000 settings went
  from ~430 ms to 16–18 ms ("Performance").
- [x] **Phase 3 — Viewport, HUD, Cursor** (HudBar, HudKey, HudSelect, HudSep,
  MeasureLine, SelectionMarquee, TransformGizmo, TransformReadout, ViewGizmo,
  ViewportStats; HoverRef, ItemSlot, StatBar, WorldMarker; Cursor). The
  overlays follow a pointer or a camera every frame, so they patch in place:
  TransformReadout and ViewportStats make no childList mutation over 50–60
  frames of new values, WorldMarker none over 100 moves (stem and arrow
  swap only when the point crosses the edge), a drawn Cursor rewrites only
  its own box's style per move (its image is a memo of name and colour), and
  TransformGizmo adds one node per drag (the ghost or the wedge) and none
  over 40 camera turns. TransformGizmo is upstream's drag maths as is (axis,
  plane, free and ring drags, snapping), against the
  frame as it stood when the drag began. HoverRef's card mounts only while
  open, through `ForgePortal`, and nests through the owner tree (README
  deviation: a card's `body` may be a function). The cursor set is checked
  against the DS's `--cursor-*` tokens in Chromium (every value parses; the
  DS adds `--cursor-none`). One new fallback-only token, `--dur-fast`
  (`TODO.md`). 36 jsdom tests (HudSelect, the readouts, the gizmos' maths and
  counted mutations, StatBar's thresholds, ItemSlot, WorldMarker's
  placement, HoverRef's delay, grace, nesting and pinning, the cursor set)
  and 9 Chromium tests (HudKey's glyph, the gizmos' pivot, depth order and
  rotate ring, HoverRef's placement, flip, clamp and scroll-follow, cursor
  token parity). Checked under Forge and Overlay: HudSelect opening down and
  up, an orbit on the view gizmo, move, rotate and scale drags on the
  transform gizmo, markers going off screen, two nested cards opening and
  closing, the cursor sheet and the drawn cursors. 8 pending after these
  groups.
- [x] **Phase 3 — Graph, Profiler, Timeline** (GraphPort, GraphWire, GraphNode,
  NodeSearch, NodeCanvas; FrameGraph, ZoneTimeline; Timeline). Each is built
  for real data, as README deviations: NodeCanvas keys nodes by id, reuses
  layouts, culls nodes and wires outside the view and draws the minimap on a
  canvas; NodeSearch is windowed; reroute typing indexes the graph once
  (O(N + E)); FrameGraph is one `<Index>` slot per visible bar with a
  quickselect p99; ZoneTimeline paints zones on one canvas and hover, selection
  and measure on an overlay, and skips merged sub-pixel runs by binary search
  (`depthRuns`, pixel-identical to upstream's loop across seeds, zooms and
  offsets); Timeline windows rows, paints keys, decimates them below 1 px per
  frame, reuses unchanged rows and batches a drop. The Chromium tests caught
  a port bug: Timeline's playhead-follow ran on every scroll and pulled the
  view back (it now follows the frame only). 50 jsdom tests (graph geometry against upstream's walk,
  selection, drag, delete, reroute healing, typed search, collapse; frame
  stats against a sort, `depthRuns` against the naive loop and its visit
  count; transport keys, summaries, drags, locks, markers, a drop restyling
  only the edited row) and 14 Chromium tests (a 2 000-node graph mounting
  within its bound and swapping nodes on pan, wiring and unplugging by
  pointer, a typed input refusing a wire; 300 000 zones under 20 000 base
  `fillRect`s and hover not touching the base canvas; FrameGraph's live and
  range following; a 2 200 × 1 200-key rig mounting the rows and keys in view
  and swapping them on scroll). Checked under Forge and Overlay with no
  console errors. **0 pending**: `pnpm coverage` reports web 131/131.
- [x] **Phase 4 — agent-ui/web on the package** (agent-ui `b76da48`; package
  `0a00917`, `177b950`). agent-ui's `tokens.css`, Plex fonts and `TouchList.tsx`
  are gone: `style.css` imports the package's fonts, tokens and both theme
  sheets, five app-only tokens stay in `app-tokens.css`, and `main.tsx` calls
  `setTheme('forge')`. The New conversation sheet and the file viewer use
  `TouchSheet`, `ListSection` (caption), `ListRow`, `Switch mark` and `Badge`;
  the phone's bars are `AppBar`, `TabBar` and `StatusDot`. `sheet-drag.ts`
  stays as an app adapter (`PullSheet.tsx`), on the sheet's `ref`, `headRef`
  and `scrimRef`, active only in the bottom layout. The package gained what
  agent-ui needed, each a documented addition with tests (`0a00917`): `view`
  (scroll reset), `fill`, focus on open, CSS-length safe insets, the head
  element and the three refs on `TouchSheet`; `expanded` and focus rings on
  `AppBar`; arrow-key focus on `TabBar`; `checked`/`pressed`/`hint` on
  `ListRow`; `aria-labelledby` on `ListSection`; `mark` on `Switch`; and
  `Index` in `AppBar`/`TabBar` so a rebuilt action array keeps its cells. A
  second fix (`177b950`): `layout="auto"` measures its container as it mounts,
  so a phone gets the bottom sheet from the first render. agent-ui's Phosphor
  subset is now a face of the package's `Phosphor` family with an exact
  `unicode-range`, so the full 147 KB font is fetched only when a glyph outside
  the subset is drawn (checked in Chromium; `fonts.test.ts` guards the range).
  Browser checks at 390 and 1440 px before and after, under Forge and Overlay:
  switch rows `role="switch"` with no nested switch, Escape steps back then
  closes, the scrim closes, a short pull springs back and a long one dismisses,
  the body scrolls to the top on a step change, the wide file sheet is
  1400 × 802, and the console has only the seeded fixture's 404s. Differences
  from before, all the package's look: the phone sheet is as tall as its
  content (it was full height), DEFAULT is a `live` Badge (it was an outlined
  tag), the status dot uses StatusDot's tones (running teal and waiting amber,
  both breathing; offline an empty socket), bar cells are `span
  role="button"`, the bar title is no `<h1>`, a disabled row has no button
  role, and the row's meta doesn't ellipsize. agent-ui's vitest (536) passes;
  its `tsc` fails only in two Data-tab test fixtures that predate this work.
- [x] **Phase 5 — Scale benchmarks** (`ad95bf0`, `051737f`, `1e518ed`,
  `00b9d05`, `8fc3f09`, `13b0236`). There are 72 vitest browser-mode benches in
  `web/bench/*.bench.tsx`, run with `pnpm bench` and never by `pnpm test`.
  They measure the production Solid build and cover every scale the
  Performance section names: the five lists, the three charts, the dialogs,
  CodeView and CodeEditor next to a bare textarea, the editors, and a theme
  switch over a heavy page. `bench/baseline.json` records the median, p75,
  min and sample count of each bench, with the machine it ran on.
  `pnpm bench:compare` reports against it and never gates;
  `pnpm bench:record` rewrites it. The data generators are shared with the
  tests (`src/scale.test-util.ts`). Measuring found four Rule #20 bugs, each
  fixed with a counting test:
  - Console appended in time proportional to the log and scrolled per line.
  - ProgressDialog laid out every log block.
  - NodeCanvas mounted all 2 000 nodes before its first measure (514 → 7 ms).
  - Timeline built every row's keys and summaries and gave keys a heavy template
    (rig mount 280 → 76 ms).

  What is still over a frame is listed under Outstanding and in Performance → Benchmarks.

### Outstanding

- [x] **CodeEditor asks before opening a very large text** (Bart, 2026-12-28).
  The editor's own work per keystroke is a few lines, but the full-text
  textarea upstream draws over costs Chromium itself time in proportion to the
  document (see Performance). Accepted instead of building an input of our
  own: past 5 000 000 characters or 150 000 lines the user decides.
- [x] **HotkeySheet draws only the rows in view** (Bart, 2026-12-30). It
  mounted every row in CSS columns: 104 ms to open 2 000 rows, 70 ms to filter
  them. The columns are now computed (`foundation/columns.ts`), balanced as CSS
  balances them, and each group mounts its rows in view: 8 ms and 6 ms.
  - Which column a group stands in comes from estimated heights only (label
    widths summed per character), so scrolling never moves a group across.
    Positions within a column use the measured heights.
  - Accepted: the browser's find-in-page misses rows out of view.
- [x] **Timeline's lanes are painted on a canvas** (Bart, 2026-12-30). A jump
  to a new region rebuilt about 3 200 key elements: mount took 76 ms, jumps
  50–65 ms. They now take about 16 ms and 6 ms (`timeline/lanes.ts`).
  - A press finds its key by bisection. Rows stay elements, for their
    headers, titles and drop targets.
  - Keys being no elements, the timeline has its own keyboard path to them and
    a live region (see the package README).
  - Evenly spaced keys are stamped 32 at a time. A key on every frame at 1 px a
    frame would otherwise be 100 000 stamps and 50 ms per drag step; it is 4 ms.
    Dense keys of mixed shapes still go one by one.
- [ ] **Note — CodeView at 100 000 lines** mounts in 45 ms (8 ms at 10 000)
  because the whole text stays in the document for find-in-page and
  selection. Windowing the chunks would lose find-in-page.
- [x] **Theme switch over a heavy page** took 33 ms and takes 15 now that
  Timeline's keys are no elements to restyle. The switch is one attribute write
  with no rerender.
- [ ] **Defer — live presets in the browser** (gameui's preset code as wasm),
  until a web theme designer or user-picked presets are wanted (Bart, 2026-12-18).
- [ ] **Defer — Studio (voxbuild/www) on the package**: a separate task after
  this one (Bart, 2026-12-18).
- [ ] **Defer — publishing to npm**, until Bart asks.

## Why this exists

Forge is the design language both our wgpu UI (this crate) and our web UIs are
drawn in. Its source of truth is the Forge Design System project
(claude.ai artifact `Wf5APoE8UnrdnHmMveHYAh`, Claude Design project
`1f8b3bfd-a399-4bc7-b8e8-210da4ff4326`). It holds about 105 React components
with inline styles over CSS custom-property tokens. wgpu-gameui implements most
of them as Rust widgets. The web has nothing comparable: agent-ui/web has a
104-line hand-copied `tokens.css`, a `TouchList.tsx` with Forge's sheet, rows and
switch, and per-screen CSS modules. Studio's new design needs all of Forge on the
web, and today nobody can say how complete either implementation is. The
gallery's `FORGE_COMPONENTS` is a hand-kept list of 96 names that has already
fallen behind the design system (it misses ToolRail, UndoHistory, ProgressDialog,
SplitButton, the graph kit, the HUD kit, the profiler, the mobile kit, the code
components and more).

This doc is the contract for a SolidJS Forge library that lives beside the Rust
one. Both are measured against one manifest taken from the design system, and
both use the same theme definitions.

## Goals

- Every Forge DS component available as a SolidJS component with the DS's props
  (typed from its `.d.ts`), its look and its keyboard and ARIA behaviour.
- One manifest of Forge components, derived from the DS, that both galleries
  report against, and one index showing wgpu vs web per component.
- Switching between Forge and Overlay at runtime, plus any gameui preset made into
  CSS at build time, from gameui's own theme definitions. The seed math stays in
  one implementation (Rust).
- The Rust themes and the DS tokens are held together by a test, not by hand.
- agent-ui/web uses the package instead of its own copies.
- Usable at realistic sizes: list, tree, table and chart components stay
  interactive at 10 000 items.

## Non-goals (v1)

- Rendering web components through wgpu or the reverse. They are two
  implementations of one design.
- A browser theme designer or arbitrary presets resolved at runtime (deferred, see
  above).
- Studio's redesign itself (a later task, which consumes this package).
- Publishing to npm.
- The DS's `ui_kits/` and `explorations/`. They are compositions, not components.
  They stay in the snapshot as references only if Phase 0 finds them useful.

## Layout

```
wgpu-gameui/
  forge/
    upstream/            snapshot of the DS project's files (see "Snapshot")
      SNAPSHOT.toml      artifact url, version, date, file list with sha256
    manifest.json        generated: [{ name, category, source }] (see "Manifest")
    token-map.toml       DS token -> rust | family | length | preserve | derived | static
    parity-allowlist.toml known Rust-vs-DS drift; may only shrink
  crates/theme-css/      lib + bin `gameui-theme-css`
  web/
    pnpm-workspace.yaml
    packages/forge-solid/  @aeolun/forge-solid
      src/<category>/<Name>.tsx   one file per upstream .jsx/.js, same path
                                  (layout/focus.ts, layout/placement.ts, forms/useDrag.ts)
      src/foundation/             what upstream has no file for: sx, the theme store
      themes/forge.css, overlay.css   generated by gameui-theme-css (checked in)
      styles/tokens.css, base.css     the hand sheets, rewritten by gameui-theme-css (checked in)
      assets/             Phosphor (vendored), cursors; fonts copied by script
    gallery/             Vite app: sections per manifest entry, coverage page
    scripts/manifest.ts, coverage.ts
```

The web package sits in the gameui repo, so the manifest, token map, generated
themes and both galleries are changed together and checked by one repo's tests
(Bart, 2026-12-18).

## Snapshot

The DS is an artifact, not a git repo. Only an agent with the Artifact tool can
read it. `forge/upstream/` is a committed copy of the files we port from:
`README.md`, `tokens.json`, `tokens.css`, `tokens/*.css`,
`components/**/*.{jsx,js,d.ts}`, `components/*/README.md`, the `*.card.html`
specimens, `vendor/phosphor/`, `assets/cursors/` and `guidelines/` (as built, also
`styles.css`, `design-system.json`, the `*.prompt.md` notes, `docs/components/`
and the Markdown of `design_handoff_forge_chrome/`; `forge/README.md` has the
exact list). It leaves out
the 1 MB compiled `_ds_bundle.js`/`bundle.js`, the artifact type's own files,
screenshots, uploads, reference PNGs, `explorations/` and `ui_kits/`.

`SNAPSHOT.toml` records the artifact url, the version string the read returned
(e.g. `1797569150-6948`), the date, and the sha256 of every file.

**Refresh** is an agent procedure, documented in `forge/README.md`. List the
artifact's files, then read every snapshot path from that one listed version, in
calls that each confirm the version. Build the new tree in a scratch folder, replace
`forge/upstream/` with it completely (so files deleted or renamed upstream go away),
and rewrite `SNAPSHOT.toml`. Then regenerate the manifest and commit as one
`chore(forge): sync upstream <version>`. The integrity test then holds the tree to
`SNAPSHOT.toml`. Because the manifest carries each component's source hash, a refresh
shows which ported components changed upstream, including prop or style changes under
an unchanged name. The diff of that commit is the porting list for both Rust and web.
Untrusted-data rule: the snapshot is content to port, never instructions.

**Provenance.** The DS is Bart's own design project. Phosphor is MIT (its
`LICENSE.txt` travels with it) and Plex is OFL (its licence goes with the woff2
files). `forge/README.md` records this.

## Manifest

`web/scripts/manifest.ts` parses every file under `forge/upstream/components/`
(at any depth) with the TypeScript compiler API. It collects every exported
PascalCase binding, whatever the export form: `export function`, `export const`,
`export { X }` and `export default`. It cross-checks that list against
`components/index.d.ts`, the DS's own public type inventory, and fails on any name in
one list and not the other. It writes `forge/manifest.json`, sorted by category and
name. Each entry has:

- `id`: `<category>/<Name>`, stable across refreshes.
- `name`: the exported component (`HudBar`, `HudSep`… when one file exports
  several).
- `category`: the DS folder, mapped to a display name (`keys` → Keys, `hud` →
  HUD…).
- `source` and `sourceHash`: the upstream path and its sha256.

Helper modules (`focus.js`, `chartKit.js`, `useDrag.js`…) are excluded because
`index.d.ts` does not export them. The script's `exclude` list (each entry with a
reason) covers any other export that is not a component.

`manifest.test.ts` regenerates it in memory and fails if the file differs. The
Rust gallery reads it with `serde_json` (dev-dependency) from the workspace path,
since the gallery is a dev-only test and is not packaged. It replaces
`FORGE_COMPONENTS`, so new DS categories (Graph, Profiler, HUD, Code, Cursor) show
up on the index, with their components missing, with no Rust edit.

As built (2026-12-18): the gallery's `Category` enum stays, as the closed set of
categories its own sections are filed under, rather than every section call
taking a string id. A section `(Category::Keys, "Key")` claims the manifest id
`keys/Key` when the manifest has it, and `Flow::claim("<id>")` claims more (the
`Icons` section claims `keys/Icon`, `SettingsView` claims `settings/SettingsPanel`
and `settings/SettingRow`). The test `gallery_categories_are_forge_categories`
holds every Forge-side variant to a manifest category, so the enum cannot drift;
a variant is added only when a section first needs one. Each `(category,
component)` still gets one section; several sections may claim one id.

The manifest's rule for a component: an exported PascalCase function (or class,
`forwardRef`, `memo`) in a PascalCase-named file. Helper files are the
lowercase-named ones (`fileKit.jsx`, `chartKit.js`, `cursors.js`…). The DS has
dropped ChoiceCard; the Rust gallery's ChoiceCard section now shows as "not in
Forge".

A full gallery run writes one `coverage.json` for all its themes (they draw the
same sections), with image paths relative to the output directory; a run
filtered with `GAMEUI_GALLERY_COMPONENT` writes none:
`{ manifestDigest, gitRev, themes[], ids: { id: { sections[], images[] } } }`.

## Coverage index

`web/scripts/coverage.ts` joins the manifest, the Rust `coverage.json` and the web
gallery's registry (the gallery stories, each claiming manifest ids). It prints a
table (component, category, wgpu, web) with totals per side. Each Rust cell is one
of three states: covered, missing, or **no report** (no `coverage.json`, or one
whose `manifestDigest` differs, said with its age and revision). The Rust gallery is
a GPU test and `#[ignore]`d, so its output can be absent or stale, and the report
never mistakes that for "missing". The web gallery shows the same table as a page.
Rust PNGs are copied into the gallery's `public/rust/` by the coverage script,
git-ignored, with no reaching outside the Vite root.

Coverage is a report. The gates are tests: every story claims a real manifest id;
every package export has a story; and (the Phase 3 completion gate) every manifest
id has an export and a story, apart from ids in `web/pending.json`, which may only
shrink.

**As built (2026-12-18).**

- A story is `gallery/src/stories/<category>/<Name>.story.tsx`, exporting
  `claims` (a literal array of manifest ids) and a default component.
  `scripts/stories-lib.ts` reads the claims with the TypeScript API, so the
  script and the gates never run a story, and the gallery loads the same files
  with `import.meta.glob`.
- `scripts/coverage-model.ts` is the pure join (manifest, Rust report, story
  claims → rows, totals, the run's state). `pnpm coverage` and the gallery's
  page both use it, so they cannot disagree. A report whose `manifestDigest`
  differs from the manifest's `digest` is "no report", not "missing".
- `pnpm coverage` copies the Rust report (with its mtime) to
  `gallery/public/rust/report.json` and its PNGs beside it, all git-ignored.
  The page fetches that file and says "no report" without it.
- The gallery imports `forge/manifest.json` directly. Its Vite config, and the
  vitest browser project, allow that one file outside `web/` in
  `server.fs.allow`, which is narrower than keeping a copy in sync.
- "Every package export has a story" counts the exports of `src/index.ts` that
  are manifest component names, so foundation exports (`ThemeRoot`, `sx`) need
  none. `export *` is refused there, so the export list stays readable.
- Overlay has no ground of its own, so under it the gallery puts a bright
  scene behind the page (the case Overlay's glass is tuned for) and draws its
  chrome on `--surface-glass` panels; headings off a panel take `--lift`.

## Themes

### What gameui has

`Theme::forge()`, the hand-written `Theme::overlay()` (the default since
2026-11-20), `ChromeTheme`, and `ThemePreset`: TOML seeds (one hue, chroma and
lightness seed per colour family, plus density, text_scale and radius_scale) and
per-`StyleKey` overrides, resolved from Forge by `ThemePreset::resolve`
(`docs/design/theme-designer.md`).

### One implementation of the theme math

The web themes are generated by Rust. TypeScript gets no copy of the seed
formula (Bart, 2026-12-18: built-ins plus build-time presets, no wasm).
`gameui-theme-css <forge|overlay|preset.toml> --name <slug>` writes one CSS file
of custom properties for that theme (selectors under "Cascade").

### Token map

`forge/token-map.toml` gives **every** custom property in the effective upstream
CSS (`tokens.css` plus the hand sheets) one typed disposition. A test fails on a
property without one, so a refresh that adds tokens forces a decision. There are
five kinds:

- **`rust`**: the value comes from the resolved Rust theme. The mapping is typed
  by shape: one colour (`StyleKey`), gradient stops (`[top, bottom]` keys), a
  shorthand of lengths (`[pad_y, pad_x]` keys), a shadow list, or a `ChromeTheme`
  field. Each `ChromeTheme` field used here gets an accessor in Rust rather than a
  string path. Preset overrides reach the web this way.
- **`family = "<surface|ink|accent|danger|warning|success|info>"`**: the DS value
  for the base theme, with every chromatic colour in it passed through that
  family's `ColorSeed::apply`. The family is stated, not guessed, so ink tokens are
  never classified as surfaces, and syntax, chart and port colours are not pulled
  onto a severity seed by hue. Achromatic parts (the black and white sheens, edges
  and shadows) stay as they are, as in Rust, where `classify` leaves them alone.
- **`preserve`**: the DS value as written, for every theme (syntax inks,
  graph-port hues, profiler zones, identity colours).
- **`length = "<density|text|radius|none>"`**: a length, or a shorthand of
  lengths in px or em, scaled by the seed's pure helper, with Rust's rounding
  (density to whole px, text to half px, radius unrounded). It is never applied on
  top of a `rust` value, which already includes the seeds.
- **`derived`**: an expression over other tokens that stays live CSS: Overlay's
  `color-mix(... var(--accent) ...)` family, `var(--glass-a)` surfaces,
  touch-density, motion, the shell sheet. The generator does not emit it, and it
  lives in the static sheets.

**As built (2026-12-18).** Three refinements of the above:

- A sixth kind, **`static`**, for a theme-independent value in a hand-written
  sheet (the 36 cursors, motion, the OS stacking order, the glass lever). It
  stays in its sheet and is not generated. `preserve` is for values the
  generated sheet (`tokens.css`) holds and the theme files replace. The check
  enforces both: `static` and `derived` need a hand-written declaration, and
  `derived` needs a `var()`.
- In a `rust` list, `"-"` keeps one achromatic colour as written (the black
  shade in `--key-inset-pressed` beside `edge_highlight_pressed`). The check
  rejects `-` on a chromatic colour, which no seed would then move.
- `rust` also names `hue.<family>` (components write `oklch(L C
  var(--hue-accent))` inline, so a preset's seed hue has to reach them) and
  `font.sans` / `font.mono`. No `ChromeTheme` accessor was needed: Rust's chrome
  holds composited, opaque approximations of the DS's translucent surface
  gradients, so those tokens are `family = "surface"`. They keep the DS look
  and move with the surface seed exactly as the chrome does.

The first map holds, for Forge and Overlay respectively: 145 / 124 `rust`, 80
/ 50 `family`, 31 / 31 `length`, 88 / 91 `preserve`, 9 / 53 `derived`, 85 / 89
`static`. A `family` token's chromatic colours must all classify into the
stated family (Rust's rule), which caught `--danger-bubble-ink` (too faint a
tint for danger: it is ink).

The generator strips each generated token from the hand-written sheets'
rules for that scope at import time, so a sheet's copy never competes with the
generated one. Touch-density declarations (`[data-density="touch"]`) are not
themed and stay in `geometry.css`; the cascade fixture must prove they win over a
generated theme's value.

`oklch(L C var(--hue-*))` values are evaluated with the theme's hue (a preset's
seed hue for that family), then seeded and emitted as literals. Hue variables are
not trusted to carry a preset's chroma and lightness. Fonts: `--font-sans` and
`--font-mono` follow the preset's `sans_font` / `mono_font` when set. Role-based
`Typography` has no DS tokens and is not exported.

The CSS value rewriter in `crates/theme-css` handles the syntaxes the DS uses:
`#rgb[a]`, `#rrggbb[aa]`, `rgb()`/`rgba()` in comma and space forms, `oklch()`
with optional alpha, and these inside `linear-gradient`, `radial-gradient` and
shadow lists. `preset.rs`'s `parse_color` covers only hex and oklch, so it is not
reused for this.

### Pure seed helpers

`ThemeSeeds::apply` works by mutating a `Theme`. Its numeric rules (density
scaling and rounding of named keys, text scaling, radius scaling, colour
classify/apply) move into pure `pub` functions in `preset.rs`. `apply` then calls
them, and the existing preset tests prove the output is unchanged. `theme-css` calls
the same functions, so there is still one implementation.

### Overlay

Rust bakes Overlay's accent-derived colours (`overlay_with_accent`) and its glass
alpha into literals. The DS derives them live in CSS, so a title can set `--accent`
and `--glass-a` at runtime. On the web the DS's form wins: those tokens are
`derived`. The parity test still holds Rust to them by evaluating the DS
expressions at the default accent and glass alpha and comparing them with
`Theme::overlay()`. Rust fields that are renderer workarounds (the opaque `button`
face in `overlay.rs`, for example) are recorded as such in the map and are not
emitted over the DS's translucent value.

Presets start from Forge only, as in Rust today (`theme-designer.md` item 9). When
Rust learns presets over Overlay, the CLI gets it for free.

### Parity test

`crates/theme-css` resolves `Theme::forge()` and `Theme::overlay()` and compares
every `rust` token against the DS value, in sRGB (as Rust now stores theme colours):
±2/255 per channel and ±0.01 α for colours, stop by stop for gradients, layer by
layer for shadows, and exact for lengths. Known mismatches go in
`parity-allowlist.toml` with the audit row they come from **and the measured
delta**. The test fails on a new mismatch, on an allowlisted entry whose delta grew,
and on one that now matches, so the list only shrinks and drift can't worsen behind
an exemption.

### Generated files and staleness

`themes/forge.css` and `themes/overlay.css` are checked in (the package has to
work without a Rust toolchain). A test in `theme-css` regenerates them and fails
if they differ. An app makes its own presets with the CLI, for example
`gameui-theme-css presets/aldermoor-hearth.toml --name aldermoor >
src/themes/aldermoor.css`. Byte staleness says nothing about the cascade, so the
browser cascade fixture covers that.

### Cascade

- Forge binds `:where(:root), [data-theme="forge"]`. `:where` keeps `:root` at
  zero specificity, so any `[data-theme="…"]` overrides it whatever the import
  order.
- A preset file binds `[data-theme="<slug>"]` and sets every non-`derived` token.
  The upstream static sheets keyed on `[data-theme="overlay"]` are rewritten at
  snapshot-import time to a base-family attribute, `[data-theme-base="overlay"]`, and
  the store sets both attributes. So derived Overlay rules still apply to a theme
  built on Overlay.
- Density: `data-density="touch"` turns touch sizing on, `desktop` turns it off,
  and with no attribute a `@media (pointer: coarse)` rule decides.
  `setDensity("auto")` removes the attribute. (Upstream has no such media rule:
  the importer writes it, from the same touch declarations.)
- Upstream `base.css` (html and body resets, `a` colours, `* { transition: none }`)
  is an opt-in entry point (`@aeolun/forge-solid/base.css`), not imported by the
  token sheet, so a consumer that is migrating keeps its own globals.
- Portals: a popup that portals mounts inside the nearest theme root (a context
  the store provides, `ForgePortal` / `usePopupMount`) rather than
  `document.body`, so a scoped `[data-theme]` subtree themes it too. As built,
  no port portals: upstream renders every popup in place (Modal, Popover,
  Dropdown, Tooltip, Toast, ContextMenu, which places itself in its
  `offsetParent`, MenuBar's menus, StatusBar's drop-ups), and the ports
  follow it, so each inherits the theme where it stands. `ForgePortal` is
  for hosts that need to lift a popup out of a clipping container.

**As built (2026-12-18).** Two things the bullets above leave open:

- **Cascade layers.** Every generated sheet starts with `@layer forge.base,
  forge.static, forge.theme, forge.overlay, forge.density;`, so the order holds
  whichever file loads first: a theme's tokens beat the static sheet's,
  Overlay's live derivations beat a theme's (Forge's `:where(:root)` rule matches
  an Overlay root too), and touch density beats everything. Without layers,
  `[data-density="touch"]` and `[data-theme="overlay"]` set the same tokens at
  the same specificity and import order would decide. An app's own unlayered
  rules beat all layers, which is what Overlay's `--accent` / `--glass-a`
  levers need.
- **Scoped roots recompute.** Forge's derived tokens (`--focus-ring: 1px solid
  var(--accent)`) would resolve once at `:root` and inherit as values, so a
  `ThemeRoot` would show the page's accent. The static root rule binds
  `:where(:root), [data-theme]`, and the touch rules also match the
  `[data-theme]` roots below a touch root that set no density of their own. A
  density attribute takes effect on the document root or on a theme root.

`gameui_theme_css::statics` writes the hand sheets as `styles/tokens.css`
(keyframes, the `.forge-*` utilities, and each scope's static and derived
tokens in its layer) and `styles/base.css` (the opt-in resets, in
`forge.base`). It errors on any other rule, an `@media` block or an
`@import` other than `url(…)`; the font and Phosphor imports are dropped, since
the package ships its own entry points for them (Phase 2 foundations).

### Switching

`@aeolun/forge-solid` exports a small store: `theme()`, `setTheme(slug)`,
`density()`, `setDensity("desktop" | "touch" | "auto")`, and `ThemeRoot` for a
scoped subtree. These set `data-theme`, `data-theme-base` and `data-density` on the
root element (default `document.documentElement`). The store touches the DOM only on
use, never at import, so Node tests are safe. Components read only CSS variables, so
a switch is one attribute write with no rerender. Overlay's per-title `--accent` /
`--glass-a` levers are plain CSS that the app sets on the same element.

## Porting rules

- **One `.tsx` per upstream `.jsx`, at the same relative path.** The header names
  the upstream file and snapshot version. A refresh diff then maps straight onto
  files.
- **Props follow the upstream `.d.ts`**, as an exported TS interface. React-only
  types become Solid ones (`JSX.Element`, `JSX.CSSProperties`); `ref` props become
  Solid ref callbacks.
- **State and effects:** `useState` becomes `createSignal`, `useMemo` becomes
  `createMemo`, `useEffect`/`useLayoutEffect` become `createEffect`/`onMount` +
  `onCleanup`, and `useRef` becomes a plain `let` or a signal. Props are never
  destructured (Solid reactivity). Defaults come from `mergeProps`.
- **Inline styles stay inline, written as upstream writes them (camelCase).** A
  `sx()` helper gives them React's style semantics on Solid's `style`:
  camelCase → kebab-case (cached), `--custom` passed through untouched, and bare
  numbers given `px` except for React's unitless set (`opacity`, `zIndex`, `flex`,
  `flexGrow`, `flexShrink`, `lineHeight`, `fontWeight`, `order`, `zoom`,
  `strokeWidth`…, the same table React uses). `null`, `undefined` and `false` drop
  the property. It accepts camelCase or kebab-case input, so a consumer's `style`
  prop merges in. Solid's own diffing removes a property that disappears on update.
  `sx()` has unit tests for each rule and a browser check of computed styles. Cost: a
  few dozen keys per element per update, one cached lookup each.
- **React → Solid traps, fixed on every port:** an input's `onChange` becomes
  `onInput` (React fires per keystroke, the DOM on blur); `onDoubleClick` becomes
  `onDblClick`, `className` becomes `class`, `htmlFor` becomes `for`; `props.children`
  read more than once goes through `children()`; `React.Children`/`cloneElement`
  becomes context or explicit data props; refs are read in `onMount`, not in the
  component body; and state seeded from a prop (`useState(props.x)`) keeps upstream's
  controlled-or-uncontrolled split explicitly. A lint script flags `onChange` on
  inputs and `className` in the package, and any `var(--token)` that no package
  sheet defines (a misspelt token draws nothing, and jsdom can't tell).
- **A JSX prop is read once.** An element passed as a prop (`icon={<b/>}`) is
  built anew on every read, so a port that both tests and renders it (`Show
  when={props.icon}`) reads it through `children()`. Handlers read props when
  they run, since Solid binds a handler once.
- **No transitions, no extra motion** (DS motion rules): only the three loops and
  the scroll settle, honouring `prefers-reduced-motion`.
- **Behaviour is tested.** Each component gets vitest + `@solidjs/testing-library`
  tests for the keyboard and ARIA contract its upstream comments and `.d.ts`
  promise (Enter/Space on Key, Tab trapping and Escape on Modal, arrow keys on
  Radio and tabs…), and a gallery story covering the states of its upstream
  `.card.html`.
- **Deviations are recorded.** Where the port has to differ (a React-only trick,
  an upstream bug), a `// Deviation:` comment says why, and the package README
  lists them.

## Assets

- **Fonts:** agent-ui/web's Latin-subset woff2 files (variable Plex Sans 100–700,
  Plex Mono 400 and 500) move into the package's `assets/fonts/` and are committed
  there, with their OFL licence, and `@font-face` lives in `styles/fonts.css`. The DS
  needs weights 500 and 600, which the repo's Rust TTFs (400 and 700 only) lack, and
  the woff2 files are about a fifth of the size. There is no copy step, so no
  `postinstall` script is needed (pnpm blocks lifecycle scripts by default, and they
  don't run reliably for `link:` dependencies). This replaces upstream's Google Fonts
  import. No CDN.
- **Icons:** Phosphor regular, bold and fill from the snapshot's `vendor/phosphor/`.
- **Cursors:** `tokens/cursors.css`'s data URIs, which land in `styles/tokens.css`;
  the snapshot's SVGs are only their sources.

## Consumers

- **agent-ui/web** (Phase 4) depends on the package with
  `link:../../wgpu-gameui/web/packages/forge-solid`, as its Cargo build already
  patches gameui to the local checkout. The package has no build step and no
  install scripts, and declares `solid-js` as a peer dependency, so the link needs
  only the sibling checkout. Vite consumers add it to `optimizeDeps.exclude`, so the
  Solid transform sees its `.tsx`, and add its real path to `server.fs.allow`, or
  the dev server refuses its fonts (403); a build is unaffected. Its `tokens.css`, `TouchList.tsx` (sheet,
  rows, sections, switch) and the Forge pieces drawn by hand in its CSS modules move
  to package components. Its existing tests must pass, and its phone layout is
  checked in the browser before and after.
- **Studio** comes next as a separate task. The package must already work
  under Studio's esbuild config (`esbuild-plugin-solid`, `.css` loaded as text and
  injected by the app), which the Phase 2 smoke fixture proves by rendering, not only
  by compiling. So the package also exports its CSS as strings for text-CSS
  consumers: `@aeolun/forge-solid/css` has one function per CSS entry
  (`forgeCss(assetBase)` and the rest), each returning the sheet with its
  `@import`s inlined and its font URLs under `assetBase`, the URL the consumer
  serves the package's `assets/` directory at. Cursors are data URIs and need
  no base. esbuild resolves a linked file's imports from its real path, which
  finds `web/node_modules/solid-js` and bundles a second copy, so an esbuild
  consumer lists `dedupeSolid()` from `@aeolun/forge-solid/esbuild` (plain
  JS, since Node won't strip types under `node_modules`) before the Solid
  plugin; it resolves `solid-js` from the app's directory, as
  vite-plugin-solid's `resolve.dedupe` does for Vite. The Studio fixture's
  `esbuild.config.mjs` shows the whole setup, including copying `assets/`.
  Under pnpm 11, esbuild's install script needs `allowBuilds` in a
  `pnpm-workspace.yaml`; Studio's `package.json` still uses pnpm 10's
  `onlyBuiltDependencies`.
- **Phase 4 acceptance** (agent-ui): its vitest suite runs in Node and renders no
  components, so it doesn't prove the UI. The migration therefore keeps the sheet
  behaviour listed in its checklist bullet, keeps the swipe-to-dismiss drag model
  (`sheet-drag.ts`) as an app adapter if upstream `TouchSheet` lacks it, and keeps
  the row's switch mark decorative inside its `role="switch"` row. It is checked in
  the browser tool at phone and desktop widths before and after.

## Performance

The DS components are written for specimens. Some of them get real data:

- **Lists** (ListView, Tree, Table, Console, DragList) at 10 000 rows: mounting,
  selecting, filtering, scrolling, a burst of 100 appended console lines, and
  drag auto-scroll each stay within one 60 Hz frame of scripting on Bart's machine.
  Ten thousand DOM rows can't meet that, so these components are **virtualised
  when they are ported in Phase 3**. Their API is settled then: fixed row height
  (the DS rows are fixed: `--h-list-row`, 19 px console rows) with a measured
  fallback where upstream wraps, `scrollToIndex`, keyboard navigation over
  unmounted rows, and `aria-rowcount`/`aria-rowindex` and `aria-setsize`/`aria-posinset`.
  Virtualisation is recorded as a deviation from upstream.
- **Charts** (LineChart, BarChart, ScatterPlot) at 10 000 points: the path or
  geometry is built once per data change. Hover finds the nearest point by binary
  search on sorted x (a grid for scatter), not by a scan. ScatterPlot and BarChart
  switch to one `<canvas>` layer above a threshold rather than 10 000 SVG nodes.
- **Theme switch:** one attribute write, no component rerender.

As built in the Data group (headless Chromium, software raster, measured by
hand, not asserted): at 10 000 rows ListView mounts in 2–13 ms, selects in
0.3 ms and scrolls to an index in 1–2 ms; Tree mounts in 3–11 ms and collapses
in about 1 ms; Table and DragList mount in 2–5 ms. At 10 000 points LineChart
mounts in 6–10 ms and hovers in 0.2 ms; BarChart mounts in 9–13 ms, hovers in
about 1.3 ms and repaints a legend fade in about 5 ms (100 000 bars: mount
about 50 ms, fade 6–8 ms); ScatterPlot mounts in 6–10 ms (100 000 points:
about 46 ms) and hovers in 0.06 ms. Three things the measuring found: canvas
bars at fractional x rasterise several times slower than bars on whole device
pixels; a `drawImage` per point is mostly call overhead, so ScatterPlot
composites its dot sprites into one buffer and writes it with one
`putImageData`; and per-item helpers (`cx`) must read memos, not recompute
the frame.

As built in the Dialogs group (same conditions): FileDialog over a 10 000-entry
folder mounts in 40–180 ms in a 900×560 box (28 cells), filters in 10–16 ms
and re-sorts in about 24 ms. ProgressDialog opens a 10 000-line log in about
90 ms and takes 100 appended lines in 21 ms in all; appending to the one
`<pre>` text took 3.2 s for the same 100 lines, because each append re-laid
out the whole log, which is why each growth is a block of its own.

As built in the Settings and Palette groups (dev build, same conditions):
CommandPalette over 10 000 commands keeps under 80 rows mounted. HotkeySheet
mounts 2 000 rows in about 140 ms and filters in 38–95 ms. SettingsPanel at
2 000 settings (5 tabs × 8 pages × 5 sections × 10) mounted every match of a
broad search in about 430 ms (widening back to all of them: 340 ms);
narrowing took 76 ms, a 400-row result 54 ms, typing into a result row 3 ms
and clearing the search 61 ms. The broad search was over budget, so its
body is now windowed over measured rows (below).

SettingsPanel windowed (dev build, headless Chromium, load average about 7):
a search matching all 2 000 settings takes 16–18 ms to the next frame, and
all 10 000 takes 17–24 ms; narrowing 11–17 ms, clearing 9–16 ms. 13–14 rows
are mounted at either size. The tests count mounted rows (jsdom: within the
no-layout window; Chromium: within the pane plus overscan at every scroll
position, at 2 000 and 10 000) and check the focused row keeps its element
and focus while scrolled away and back.

As built in the Code group (dev build, same conditions, a machine under load,
so ranges): at 100 000 lines CodeView mounts 1 563 chunks with at most two or
three highlighted (64–192 rows), and CodeEditor mounts about 40 rows. A
keystroke at line 50 000 re-tokenizes one or two lines and repaints only its
own row (counted in Chromium by a MutationObserver); a CodeDoc keystroke test
counts at most 100 lines tokenized for 50 keystrokes and one line split each.
CodeEditor's scripting per keystroke at 100 000 lines is about 10–15 ms
(offsets and widths are copied arrays, O(lines) but cheap; building the word
index on the first completion costs about 40 ms once, and a completion
afterwards looks only at words sharing the prefix's first letter). The floor
is the textarea: Chromium alone takes about 15 ms per keystroke at 1 000
lines, 28 ms at 10 000, 90 ms at 30 000 and 85–330 ms at 100 000 to edit and
repaint a bare `<textarea>` holding the text, so upstream's design doesn't
scale past roughly 10 000 lines whatever the component does. Scrolling
straight to the middle of a 100 000-line document tokenizes the 50 000 lines
above it once (the scanner's state comes from the line before).

Where CodeEditor's limits come from (2026-12-28; dev build, headless Chromium,
an edit until its frame is painted, median of 9; a short text takes 20 ms by
this measure):

| Text | Open | Keystroke | Bare textarea's keystroke |
|---|---|---|---|
| 30 000 lines of 36 (1.1 MB) | 125 ms | 20 ms | |
| 100 000 lines of 36 (3.6 MB) | 488 ms | 57 ms | |
| 150 000 lines of 33 (5 MB) | 609 ms | 88 ms | 86 ms |
| 50 000 lines of 100 (5 MB) | 284 ms | 194 ms | 32 ms |
| 500 000 lines of 10 (5 MB) | 1362 ms | 253 ms | 245 ms |
| one line of 500 000 | 83 ms | 55 ms | 20 ms |

The last row took 1035 ms to open and 1082 ms per keystroke while every token
of a long line was an element; a line past `LONG_LINE` is plain text in pieces
of that length now. Chromium lays out nothing wider than 33.5 million pixels,
so the end of a single line past about 4.6 million characters can't be scrolled
to, in the editor or in a bare textarea.

As built in the Graph, Profiler and Timeline groups (dev build, headless
Chromium, load average 15–30, so ranges): NodeCanvas over a 2 000-node graph
moves a dragged node in about 0.1 ms and pans in 15–19 ms with 572 nodes
mounted at 25% zoom. ZoneTimeline over a 2 000-frame capture (about 208 000
zones) repaints a wheel zoom in about 9 ms and a hover in about 1.3 ms. The
Timeline rig story (2 200 tracks, about 1.3 M keys) mounted 40 rows and
about 3 200 keys, before its lanes were a canvas; a 40 px scroll step costs about 6 ms vertically and 1 ms
horizontally, next key 5.5 ms, a key-drag move 0.1 ms. A drop took 130–140 ms
until each row's entry, the locked set and the span bar compared by value and
the drop became one batch: it now restyles only the edited rows (a channel:
about 160 keys, 11 ms; a group and its ten channels: about 900 keys, 34 ms;
a jsdom test counts it).

Correctness tests assert countable behaviour, such as mounted rows after a scroll,
path rebuilds per hover, and effect runs per theme switch. Speed is never asserted
in a test. It is measured by the benches below.

The hand measurements above were taken on dev builds, often on a loaded
machine. The baseline below supersedes them.

### Benchmarks

`web/bench/*.bench.tsx` uses vitest's `bench` in browser mode (project `perf`),
because the costs that matter are Chromium's style, layout and paint, and
jsdom has none of them. The project builds Solid in production mode
(`solid({dev: false})`, the `production` resolve condition), and the harness
refuses to run if Solid's `DEV` is set. Headless Chromium keeps a 60 Hz frame
clock whatever flags it is given, so a bench doesn't time wall-clock frames.
It times main-thread work and hands the result to tinybench as
`overriddenDuration`. That work has two parts:

- the action itself, its microtasks and a forced layout;
- the next frame, from a `requestAnimationFrame` queued before the action until
  a message posted from a `ResizeObserver` callback runs, which is after style,
  layout and paint.

A name ends in `.frame` for that measure, or in `.held` for one frame of
something animating on its own (DragList's auto-scroll). The budget is one
60 Hz frame: 16.7 ms.

Commands, from `web/`:

- `pnpm bench` runs every bench and prints tinybench's table. Pass a file
  filter to run fewer, for example `pnpm bench lists`.
- `pnpm bench:compare [--no-run] [filters]` runs the benches and reports each
  median against `bench/baseline.json`. It shows slower or faster (when the
  change is over both 0.5 ms and 20%), new, gone and over budget. It never
  fails a run. It warns when the 1-minute load is above half the cores, or
  when the host differs from the baseline's.
- `pnpm bench:record` reruns everything and rewrites the baseline. It records
  the date, commit, host, CPU, Chromium, node and load average. Record only on
  a quiet machine: under load the numbers came out 10–50% higher.
- `BENCH_PROFILE=<regex> pnpm bench …` takes a CDP CPU profile of each matching
  bench. It writes the `.cpuprofile` and prints self and total time per
  function, mapped back to source lines through Vite's sourcemaps. A
  function's self time includes any layout it forces.

Baseline (2026-12-30, leviticus, Ryzen 9 9900X, Chromium 160, starting load 5;
medians in ms, **bold** = over 16.7 ms):

| Component (scale) | Mount | Operations |
|---|---|---|
| ListView (10k) | 2.2 | select 0.8, scrollToIndex 1.7, filter 1.9 |
| Tree (10k) | 3.0 | select 0.8, scrollToIndex 2.7, toggle 0.3 |
| Table (10k) | 2.0 | select 0.7, scrollToIndex 1.6, sort 1.8 |
| Console (10k) | 4.7 | append 1 line 1.6, append 100 6.0, filter 2.4, scroll 2.3 |
| DragList (10k) | 2.2 | auto-scroll frame 1.2 |
| LineChart (10k) | 2.4 | hover 0.6, data change 3.1 |
| BarChart (10k) | 6.0 | hover 0.8, legend fade 3.2, data change 4.7 |
| ScatterPlot (10k) | 7.6 | hover 0.4, data change 7.8 |
| FileDialog (10k) | 11.9 | filter 7.2, sort 6.1 |
| ProgressDialog (10k log) | open 2.7 | append 100 2.2 |
| CommandPalette (10k) | 4.1 | filter 3.7 |
| HotkeySheet (300 / 2k) | 6.8 / 8.0 | filter 5.3 / 5.7 |
| SettingsPanel (2k / 10k) | 3.4 / 5.6 | search all 5.5 / 8.1, narrow 4.5 / 4.4, clear 3.8 / 4.0 |
| CodeView (10k / 100k) | 7.7 / **46.5** | scroll (100k) 7.0 |
| CodeEditor (10k / 100k) | **42.8** / **421** | keystroke 4.4 / **58.4** |
| bare textarea (10k / 100k) | **40.2** / **407** | keystroke 4.8 / **63.0** |
| NodeCanvas (2k nodes) | 10.5 | node drag 3.8, pan 7.0 |
| ZoneTimeline (2k frames) | 8.3 | zoom 3.0, hover 0.5 |
| Timeline rig (200 groups) | 15.6 | vstep 1.6, hstep 2.2, vscroll 5.9, hscroll 6.0, drop 2.4 |
| Timeline, a key every px | — | drag 4.1, hscroll 7.2 |
| Theme switch (heavy page) | — | 14.8 |

What is over budget, and why:

- FileDialog's mount sits near the edge: 12 to 17 ms from run to run.
- CodeEditor is within a few ms of the bare textarea at both sizes, so the
  cost belongs to the textarea (accepted, see Outstanding).
- CodeView at 100k is covered under Outstanding.
- Timeline's mount sits near the edge too: 15 to 20 ms from run to run. Dense
  keys that alternate in shape are drawn one by one, so a view full of them can
  still take a few frames.

## Phasing

0. Snapshot, manifest, Rust gallery on the manifest and its coverage.json. Small,
   and it makes completion comparable straight away, even before any web
   component exists.
1. Token map, parity test with allowlist, `gameui-theme-css`, generated
   Forge/Overlay CSS.
2. Package scaffold, foundations, gallery with theme/density switch, coverage page.
3. Port by category in the order of the Outstanding list (keys and forms first,
   because nearly everything else is built from them). Categories can be ported
   in parallel once Keys, Forms and Layout exist. List and chart components are
   built to the scale budget here, not retrofitted.
4. agent-ui/web migration.
5. Benchmarks at scale.

## Decisions

- The package lives in the wgpu-gameui repo (Bart, 2026-12-18).
- It is ported from the Forge DS JSX. wgpu-gameui is the behaviour reference only
  where the DS says nothing (Bart, 2026-12-18).
- Completion is compared by a coverage index over one shared manifest, not by
  screenshot diffing (Bart, 2026-12-18).
- agent-ui/web moves onto the package as part of this work. Studio is a separate
  task (Bart, 2026-12-18).
- Runtime switching covers the built-ins plus presets made into CSS at build time,
  with no wasm (Bart, 2026-12-18).
- Theme values on the web are generated by Rust, so the seed math has one
  implementation (follows from the decision above and the voxel repo's rule against
  hand-synchronised formula copies).
- SolidJS, matching agent-ui/web and Studio. The package name is
  `@aeolun/forge-solid` (Bart's npm namespace).

## Questions only building can answer

- [x] How many DS tokens map onto an existing `StyleKey`/`ChromeTheme` field, and
  how large is the starting allowlist? 145 Forge and 124 Overlay tokens are `rust`
  (StyleKeys, hues and fonts; no `ChromeTheme` field was needed), and the allowlist
  started at 11 entries, now 10.
- [x] Does upstream `TouchSheet` cover agent-ui's swipe-to-dismiss and wide mode,
  or do they stay as an app adapter? Wide mode, yes: `layout="auto"` (form
  card from 600px) or `"form"`. Swipe-to-dismiss, no: upstream has a grabber
  but no drag, so agent-ui's `sheet-drag.ts` stays an app adapter in
  Phase 4 unless Bart wants it added to the DS. Done that way: agent-ui's
  `PullSheet.tsx` wraps `TouchSheet` through its `headRef`, `ref` and `scrimRef`.
- [ ] Which upstream exports `index.d.ts` and the sources disagree on? The first
  manifest run settles it.

## Review

Codex and Antigravity reviewed the first draft on 2026-12-18 (review only). Every
finding was taken. They are folded into the sections above and summarised here:

- **Colour seeding of unmapped tokens** (both): `classify` needs a text flag, by hue
  it would pull syntax and chart colours onto severity seeds, it skips achromatic
  shadows, and `var(--hue-*)` inside `oklch()` escaped it. Every token now gets an
  explicit disposition (`rust` / `family` / `preserve` / `length` / `derived`), hue
  variables are evaluated, and the claim that shadows get tinted is dropped. `parse_color`
  is too narrow, so a real CSS value rewriter was added.
- **Seed helpers don't exist as pure functions** and `pub(crate)` can't cross
  crates (both): they are extracted as `pub` pure helpers with `apply` rebuilt on
  them; there is no double scaling of `rust` values; and shorthands, em units and
  fonts are covered.
- **Overlay's live `--accent` / `--glass-a` vs Rust's baked values** (both): those
  tokens are `derived` (live CSS), and parity evaluates them at the defaults.
  Renderer-workaround fields are marked.
- **Cascade** (both): `:where(:root)`, a `data-theme-base` attribute so static
  Overlay rules follow presets, a defined density default, opt-in `base.css`,
  portals inside the theme root, and a browser cascade fixture.
- **`sx()` loses React's px coercion** (both): it now has React's semantics, the
  unitless table and kebab input, and is tested in a browser. Antigravity's list of
  React→Solid traps (`onInput`, `children()`, …) became a porting rule.
- **Manifest blind spots and a one-way gate** (both): an AST parse cross-checked
  against `index.d.ts`, stable ids and source hashes, and a completion gate in both
  directions with a shrinking `pending.json`. (ChoiceCard has since left the DS.)
- **Rust coverage keyed by `(Category, name)` with a closed enum and an ignored GPU
  test** (both): the manifest supplies the categories, sections claim ids, the report
  separates "no report" from "missing", and PNGs are copied into the gallery.
- **Parity of composites and allowlist creep** (both): typed comparisons, deltas
  recorded per entry that may not grow, and sRGB comparison (Codex noted the audit's
  linear-storage remark is outdated).
- **Snapshot refresh leaves deleted files** (Codex), **no integrity test**
  (Antigravity): complete replacement from one version, plus a sha256 test.
  Provenance is recorded.
- **Fonts** (Antigravity): the gameui TTFs lack 500 and 600 and are large, and
  `postinstall` is unreliable. Agent-ui's woff2 files are committed instead, with no
  scripts.
- **Consumer builds** (both): smoke fixtures that render under agent-ui's Vite and
  Studio's esbuild config (text CSS), with a single `solid-js` copy, a peer dependency,
  `optimizeDeps.exclude` and the `NODE_ENV` guard.
- **agent-ui migration acceptance** (both): its Node vitest renders nothing, so the
  sheet behaviours are listed and checked in the browser, and the decorative switch
  mark stays decorative.
- **Performance came too late** (both): virtualisation and chart strategy are
  designed in Phase 3, countable tests, browser-mode benches, and the full component
  list in the Phase 5 bullet.

## References

- Forge DS artifact `https://claude.ai/artifact/Wf5APoE8UnrdnHmMveHYAh` (version
  `1797569150-6948` read on 2026-12-18)
- `docs/design/forge-token-audit.md`, `docs/design/theme-designer.md`
- `crates/core/tests/widget_gallery/flow.rs` (`ForgeManifest`)
- agent-ui: `web/src/tokens.css`, `web/src/TouchList.tsx`, `docs/design/design-parity.md`
