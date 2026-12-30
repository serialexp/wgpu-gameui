# Forge design system: changes to make

A work list for the agent that maintains the Forge design system. Paths are
relative to the design system's root. It was checked against the source of
version `1798075048-e38b` (2026-12-30): four components (ProgressBar, Banner,
Skeleton, SpanTabs) were read in that version, the rest are unchanged since
`1797569150-6948`.

"Mouse-only" below means that the element has an `onClick` or `onMouseDown` but
no `tabIndex` and no key handler, so the keyboard can't reach it and a screen
reader doesn't know that it does anything.

Priorities:

- **P1**: something doesn't work, or can't be done at all without a mouse.
- **P2**: it works, but with a missing role or name, or a visual fault in some
  sizes or themes.
- **P3**: polish and consistency.

## 1. Decide these patterns first

Most items further down are one of these six patterns missing from one more
component. Settling each once, as a shared helper beside
`components/layout/focus.js`, makes the rest mechanical.

- [ ] **Row lists (P1).** One Tab stop for the whole list, ↑/↓ and Home/End
  move, Enter or Space activates, letters jump where the list is long.
  `role="listbox"` with `option`, or `tree`/`treeitem`, or `grid`/`row`, and
  `aria-activedescendant` for the current row. UndoHistory already does this;
  make it the reference. The README says lists and trees show focus as the
  accent selection, but most of them can't be focused at all.
- [ ] **Tabs and radio groups (P1).** One Tab stop, arrows move between tabs,
  `tablist` / `tab` / `aria-selected`. SpanTabs, Radio and the mobile TabBar are
  the references (the TabBar sets the roving `tabIndex` but has no arrow keys,
  so its other tabs can't be reached).
- [ ] **Menus (P1).** `menu` / `menuitem` / `menuitemcheckbox`, focus moves in
  on open and back to the opener on close, ↑/↓, Home/End, Enter, → opens a
  submenu and ← closes it, letters jump. The opener has `aria-haspopup` and
  `aria-expanded`.
- [ ] **Dialogs and popups (P1).** Focus moves in on open, Tab stays inside a
  modal one, Escape closes, focus returns to the opener. Modal's focus trap
  is the reference; take it out into a helper.
- [ ] **Drag handles (P1).** Anything dragged along one axis is a `slider` or a
  `separator` with `aria-valuenow`: arrows step, Shift steps ×10, Home/End go to
  the ends. Slider and Scrubber are the references. Two-axis handles
  need arrows on both axes, and a value text.
- [ ] **Charts and canvases (P2).** Everything told by hover needs a second
  way: a text summary (`role="img"` with a label), and arrows that move the
  hover from point to point.

Two more general rules to write into the README:

- [ ] **Name every glyph key (P2).** A key whose content is `×`, `…`, `⋯`, `▾`,
  `◂` or `▸` needs an `aria-label`. `Key` passes only `title` on: give it a
  `label` prop.
- [ ] **A component handles a key once (P2).** Containers that listen for keys
  (VideoPlayer, FileDialog, Timeline) must ignore events that a focused child
  already handled (`e.defaultPrevented`) and events typed in a text field.

## 2. Things that are broken

- [ ] **P1 `layout/DocumentTabs`**: the `⋯` key at the end has no `onClick`,
  and no prop to give it one, so it does nothing. Give it a menu of all
  documents, or remove it.
- [ ] **P1 `forms/VectorField`**: the values are plain spans. A number can be
  scrubbed by its axis letter but never typed. Use NumberField's editing: click
  to type, Enter/Escape, ↑/↓ and Shift for ×10.
- [ ] **P1 `dialogs/FileDialog`**: keys typed in the new-folder field bubble to
  the listing, so Backspace goes up a folder and letters move the selection.
- [ ] **P1 `media/VideoPlayer`**: it acts on keys that a focused control inside
  it already handled. Space on the play key toggles twice (nothing happens) and
  ←/→ on the scrubber seek twice.
- [ ] **P1 `timeline/Timeline` in Overlay**: the playhead's frame number is
  drawn in `--surface-app`, which Overlay sets to `rgba(0,0,0,0)`. It is
  invisible. Use `--ink-on-accent-key`. See also section 3.
- [ ] **P2 `mobile/Composer`**: the textarea's content-box height is set to
  `scrollHeight`, which includes its 22 px of padding. One line is drawn 66 px
  high, and the six-line maximum holds five.
- [ ] **P2 `mobile/TouchSheet`**: `layout="auto"` measures the content box, so
  near the breakpoint (600–631 px) it flips between the two layouts. Measure the
  border box.
- [ ] **P2 `mobile/TouchSheet`**: the form card is 2 px wider than `width`
  (content-box plus the border).
- [ ] **P2 `keys/FilterChip`**: in a narrow row the chips shrink to
  `--hit-min` and their labels overlap. They need `flex-shrink: 0`; the row
  scrolls.
- [ ] **P2 `code/CodeEditor`**: the character width is measured once. After a
  theme or font change the completion popup and the tips are in the wrong place.
- [ ] **P2 `layout/Pager`**: ◂ and ▸ stay clickable on the first and last page.
- [ ] **P2 `layout/DocumentTabs`**: the × of a tab that isn't hovered is
  invisible but still takes clicks.
- [ ] **P2 `data/LineChart`, `data/BarChart`**: the axis gutter assumes 6 px a
  character. Overlay's font is wider, so a label like "90 ms" wraps. Measure the
  text, and never wrap a tick label.
- [ ] **P2 `media` (`useMedia`)**: the interval that simulates the download
  never stops.
- [ ] **P2 `forms/ProgressBar`**: `label` isn't shown when `slim` is set.
- [ ] **P3 `data/DragList`**: rows are a fixed 23 px. Use `--h-drag-row`.
- [ ] **P3 `timeline/Timeline`**: labels of markers close together overlap when
  zoomed out. Drop or shorten the ones that don't fit (the selected one wins).
- [ ] **P3 `viewport/ViewGizmo`, `palette/HotkeySheet`, `data/Waffle`**: they
  fade on hover or while filtering with a CSS transition, although state changes
  are meant to be instant. Remove them or write down the exception. (ScrollArea's
  thumb and SplitView's slide are movements, not state changes.)
- [ ] **P3 `mobile/TouchSheet`**: it shows a grabber but can't be swiped away.

## 3. Tokens

- [ ] **P1: used but not defined.** These have a fallback at the place of use,
  so a theme can't change them. Define them, or use an existing token:
  - `--surface-well` (`mobile/Composer`)
  - `--warn-text` (`mobile/ListRow`)
  - `--z-modal` (`mobile/TouchSheet`; the scale has only `--z-sheet` 50,
    `--z-tooltip` 60 and `--z-drag` 90)
  - `--dur-fast` (`viewport/ViewGizmo`)
- [ ] **P1: an opaque background token.** Overlay's `--surface-app` is fully
  transparent, because the game shows through. Components also use it as "an
  opaque colour behind content" and as an ink. Add a token for the opaque use
  (for example `--surface-app-opaque`) and use it in:
  - `mobile/SplitView`: the pushed detail shows the list through it
  - `mobile/ListSection`: rows scroll visibly under the sticky header
  - `data/LineChart`: the fill of the hover dot and the background of the
    reference label
- [ ] **P2: states that Overlay doesn't restate.** Overlay sets its own danger
  key (top, bottom, ink) but inherits Forge's hover and pressed gradients, so
  the key changes hue when hovered. It also inherits `--warn-rule`. Set them for
  Overlay, or say that they are shared on purpose.

## 4. Keyboard, roles and names, by component

### Forms

- [ ] **P1 `Dropdown`**: the trigger is a plain `div` that can't be focused, and
  only Escape works. Make it a `combobox` with a `listbox`: Enter, Space or ↓
  open, arrows move, letters jump, Enter picks.
- [ ] **P1 `ComboBox`**: no arrows, Enter or Escape in the list, no `combobox`
  role. Do it as CommandPalette does.
- [ ] **P1 `VectorField`**: see section 2; the axis letter as in PropertyRow.
- [ ] **P2 `PropertyRow`**: the scrub label is mouse-only, the step keys have no
  names.
- [ ] **P2 `SearchField`**: rows of the scope sheet are mouse-only without menu
  roles; the clear key and the input have no accessible name.
- [ ] **P2 `TagInput`**: each tag's × is a mouse-only span. Let ←/→ move
  through the tags and Delete remove one.
- [ ] **P2 `ProgressBar`**: has `role="progressbar"` now, but not
  `aria-valuenow`, `aria-valuemin` and `aria-valuemax` (leave `valuenow` out
  when indeterminate).

### Layout

- [ ] **P1 `Group`**: the fold header is mouse-only, without `aria-expanded`.
- [ ] **P1 `Pager`**: cells are mouse-only. Buttons in a `nav`,
  `aria-current="page"`.
- [ ] **P1 `Breadcrumb`**: crumbs are mouse-only. Links or buttons in a `nav`,
  `aria-current` on the last.
- [ ] **P1 `Splitter`**: mouse-only. `separator` with a value, arrows, and
  Enter to collapse if it can.
- [ ] **P1 `DocumentTabs`**: `role="tab"` without a `tablist`; every tab is a
  Tab stop and arrows do nothing; the × is mouse-only (Delete closes a tab).
- [ ] **P2 `ScrollArea`**: the scroller can't be focused, so a panel with
  nothing focusable inside can't be scrolled by keyboard.
- [ ] **P2 `Popover`**: no role, no Escape, no focus handling, × has no name.
- [ ] **P2 `SegmentedTabs`**: separate toggle keys, each a Tab stop. Use the
  tabs pattern.

### Feedback

- [ ] **P1 `Tooltip`**: opens on hover only. Open it on keyboard focus too,
  close it on Escape, add `role="tooltip"` and `aria-describedby`.
- [ ] **P2 `Toast`**: not announced. `role="status"`, or `alert` for errors, in
  a live region that is always there; × has no name.
- [ ] **P2 `Banner`**: the same: `status`, or `alert` for danger.
- [ ] **P3 `Skeleton`**: the `lines` form isn't `aria-hidden`; the bar form is.
- [ ] **P3**: only StatusDot and ScrollArea respect `prefers-reduced-motion`.
  Spinner and BusyDots don't; decide what they do instead.

### Data

- [ ] **P1 `Tree`**: mouse-only, no roles. `tree` / `treeitem`,
  `aria-expanded`, `aria-level`; → opens, ← closes or goes to the parent. A
  disabled group must still open and close.
- [ ] **P1 `Table`**: rows are mouse-only; sorting by header is mouse-only and
  has no `aria-sort`.
- [ ] **P1 `DragList`**: mouse-only. Choose a keyboard way to reorder (for
  example Alt+↑/↓) and announce the new position.
- [ ] **P1 `AssetGrid`**: mouse-only. Arrows move in two directions, Enter opens.
- [ ] **P2 `ListView`**: has arrows and Enter, but no `listbox`/`option`.
- [ ] **P2 `LineChart`, `BarChart`, `ScatterPlot`, `Waffle`**: values are shown
  on hover only (charts pattern).

### Chrome (and `keys/SplitButton`)

- [ ] **P1 `MenuBar`**: mouse-only, no roles. `menubar`; ←/→ between menus, ↓
  opens.
- [ ] **P1 `MenuSheet`**, and so `ContextMenu` and submenus: no arrows, no
  Enter, no roles; Escape only works because the owner handles it.
- [ ] **P1 `DockPanel`**: tabs and header keys are mouse-only, without tab roles.
- [ ] **P1 `FloatingWindow`**: the title bar's keys are mouse-only spans; moving
  and resizing need a pointer. Use Key, and choose a keyboard way to move and
  resize.
- [ ] **P1 `StatusBar`**: a zone has `role="button"` but no `tabIndex`; toggles
  are plain spans.
- [ ] **P2 `Console`**: a row with detail opens by click only.
- [ ] **P2 `SplitButton`**: the menu key has no `aria-haspopup` or
  `aria-expanded`; the menu as in MenuSheet.
- [ ] **P3 `ToolRail`**: it is a `toolbar`, but each tool is a Tab stop and
  arrows do nothing; docking to another edge needs a drag.

### Dialogs and palettes

- [ ] **P1 `dialogs/FileDialog`**: places, crumbs and column headers are
  mouse-only; the × that unpins a place appears on hover only; the listing has
  no `listbox`/`option`; Tab leaves the dialog.
- [ ] **P1 `palette/HotkeySheet`**: with `onEdit`, rows are mouse-only. Focus
  isn't kept inside.
- [ ] **P2 `palette/CommandPalette`**: focus isn't kept inside.

### Editors, inspector, sidebar

- [ ] **P1 `editors/ColorPicker`**: the plane and the hue strip are
  pointer-only: a two-axis handle and a `slider`.
- [ ] **P1 `editors/CurveEditor`**: adding, moving and deleting points is
  pointer-only.
- [ ] **P1 `editors/GradientRamp`**: stops can only be moved with a mouse, and
  have no roles. Each stop is a `slider`.
- [ ] **P1 `inspector/PropertyGroup`, `sidebar/DockSection`**: headers are
  mouse-only, without `aria-expanded`.
- [ ] **P3 `FileField`**: the well opens by click only (its keys can be
  focused, so nothing is out of reach).

### Code

- [ ] **P1 `CodeEditor`**: Tab always indents, so the keyboard can't leave the
  editor. Usual answer: Escape, then Tab, moves on. Say so in the README.
- [ ] **P2 `CodeEditor`**: the completion popup has no `listbox`/`option` or
  `aria-activedescendant`; a diagnostic's text is shown on hover only (show it
  for the caret's line too, or on a key).

### Graph, timeline, profiler, viewport

- [ ] **P1 `graph/NodeCanvas`**: wires can't be made, removed or rerouted by
  keyboard, and nodes can't be selected one at a time (only Ctrl+A). The
  minimap and the zoom reset are mouse-only.
- [ ] **P1 `graph/GraphNode`**: the fold arrow and the ports are mouse-only.
- [ ] **P1 `timeline/Timeline`**: a key can't be selected or moved without a
  mouse. The group arrow, markers and range handles are mouse-only. Our web
  port is getting a keyboard path for keys now, because it will paint its
  lanes on a canvas; what it does can serve as a proposal.
- [ ] **P2 `profiler/FrameGraph`, `profiler/ZoneTimeline`**: bars and zones are
  pointer-only (charts pattern).
- [ ] **P2 `viewport/ViewGizmo`**: the knobs and the projection label are
  mouse-only.
- [ ] **P3 `viewport/TransformGizmo`**: handles are pointer-only. A numeric
  field beside it may be enough; say so if it is.

### Mobile

These work with keyboards too (tablets, narrow desktop windows).

- [ ] **P2: no focus ring.** `ListSection` (fold row), `Composer` (context
  meter), `ListRow` and `AppBar` (cells) set `outline: none` and draw no ring.
  Use `useFocusRing`.
- [ ] **P2 `ListRow`**: `aria-selected` isn't allowed on `role="button"`. Use
  `aria-pressed`, `aria-current` or the row list pattern.
- [ ] **P2 `TouchSheet`**: doesn't take focus when it opens, doesn't keep it,
  and has no accessible name.
- [ ] **P2 `TabBar`**: needs arrow keys (section 1).

## 5. Say how much each component holds

- [ ] **P3.** HotkeySheet, the lists, Table, Console and Timeline mount every
  row or key. That is fine for a mock-up, but the README of each could say how
  many rows it is meant for, so that ports know when they must draw only what
  is visible.
