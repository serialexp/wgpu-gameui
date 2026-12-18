# Forge Design System

Dark "workstation" UI for desktop creative tools — first shipped as a level editor (`wgpu-gameui`).
Skeuomorphic and measured: real depth, tangible press feedback, carved text, sharp 1px corners.
Deliberately opposed to flat gray-on-gray tool UI.

## Sources
Migrated from the original Forge design project (https://claude.ai/design/p/99d589dc-cb08-42bb-8219-77a42516280d) — no external codebase or Figma. Its exploration files now live in `explorations/`; its uploaded reference images in `assets/reference/`:
- `explorations/4a Widget Gallery.dc.html` — 33 widgets + Inspector assembly + Foundations census (primary source)
- `explorations/4a Level Editor.dc.html`, `explorations/4a Menu Bar.dc.html` — assembled application
- `design_handoff_forge_chrome/` — `README.md`, `tokens.md`, `opaque-colors.md` (flat sRGB for non-browser renderers), `widget-tokens.md`, `splitter.md`
- `explorations/Forge Widget Gallery (standalone).html` — offline export of the gallery

**Read `design_handoff_forge_chrome/opaque-colors.md` when implementing outside a browser** (wgpu, Qt, ImGui): the CSS tokens here are alpha washes that only resolve correctly in a compositor.

## Index
| Path | What |
|---|---|
| `styles.css` | Entry point — `@import`s every token file. Link this one file. |
| `tokens/colors.css` | Named colour roles: accent, danger, warn, ok, axis, 24-step ink ladder, surfaces, key/well washes |
| `tokens/typography.css` | Plex Sans/Mono, size scale 9–12px, tracking, carve shadows |
| `tokens/geometry.css` | Radius, travel, bar/row/control heights, gaps, z-order |
| `tokens/depth.css` | Inset/drop shadow stacks for keys, wells, chips, sheets |
| `tokens/motion.css` | Scroll settle (the one transition) + the three loops (spin, shimmer, pulse) |
| `tokens/fonts.css` | IBM Plex via Google Fonts |
| `vendor/phosphor/` | Phosphor Icons 2.1.2 (MIT): regular, bold, fill — woff2 + stylesheet each; imported by `tokens/icons.css` |
| `tokens/overlay.css` | Overlay theme — Forge retuned for in-game UI, active only under `data-theme="overlay"` (see OVERLAY THEME) |
| `guidelines/` | Foundation specimen cards (Colors, Type, Depth, Spacing, Motion, Focus, Brand) |
| `components/` | 65 React components in 12 groups, each with `.d.ts` + `.prompt.md` |
| `components/card-runtime.js` | Preview helper for cards (uses bundle if present, else transpiles sources) |
| `ui_kits/node-editor/` | Node editor — material + logic graphs on `NodeCanvas`, Inspector bound to the primary node |
| `ui_kits/level-editor/` | The assembled editor, interactive; `docking.html` — tear-off tabs + dockable floating windows |
| `ui_kits/city-hud/` | In-game HUD, citybuilder's layout in Forge tokens — menu + speed, resources, clock, floors, build menu, agent panel, world markers, management modals |
| `explorations/` | Original design explorations (widget gallery, level editor, palette, press test, fantasy theme) |
| `assets/reference/` | Reference images uploaded during design (sprite sheets, screenshots) — not shipped UI assets |
| `components/Cover/preview.html` | Homepage tile |
| `assets/notes/SKILL.from-standalone.md` | Agent-skill entry |
| `tokens.json` | Every literal token value: colours and shadows in two themes (`forge`, `overlay`), sizes, radii, hues, type sizes, z-order. Change values here or on this page, not in the stylesheets |
| `tokens.css` | Generated from `tokens.json`; `styles.css` imports it first |
| `components/bundle.js` · `bundle.css` · `index.d.ts` | The compiled components (`window.ForgeDesignSystem_1f8b3b`), the stylesheets previews load after `tokens.css`, and the props of every export |
| `components/<Comp>/` | Each component's guide (`README.md`) and live preview (`preview.html`, which hosts its card through `components/card-preview.js`) |
| `archived/` | The earlier text of each stylesheet whose values moved into `tokens.json` |

### Components
- **chrome/** Console (log body for the bottom dock) · ContextMenu · DockPanel · MenuBar · MenuSheet · StatusBar (zones with `detail` open drop-ups) · StatusDetail (drop-up body) · ToolRail (docked viewport tool rail; keys/Toolbar is the inline well strip) · UndoHistory (undo stack, linear)
- **code/** CodeEditor (source editor: diagnostics, completion, auto-indent) · CodeView (read-only highlighted listing, agent-ui tool-output geometry) — inks are `--syn-*` in `tokens/syntax.css`, one per wgpu-gameui `SyntaxTheme` field
- **cursor/** Cursor (draws a Forge cursor at a point — remote players, placement chips) · ForgeCursors (CSS values, tintable) — 35 pointers (editor + RTS/citybuilder tools and orders), tokens in `tokens/cursors.css`, SVGs in `assets/cursors/`, all generated from `cursors.js`
- **data/** AssetGrid · BarChart (stacked, cap marks, linked hover, right-axis line overlay) · CountBubble · DragList · DropZone · LineChart (multi-series, gaps, area fade, column reduction) · ListView (flat, two-line, grouped) · MiniMeter · ScatterPlot (calibration well) · Table · Thumb · Tree · Waffle
- **dialogs/** AlertDialog · ConfirmDialog · FileDialog (open / save as / choose folder — in-app, OS-independent) · ProgressDialog (long tasks: steps, log, cancel / background) · PromptDialog (over layout/Modal)
- **editors/** ColorPicker · CurveEditor · GradientRamp
- **feedback/** Badge (chip / tag / pill) · Banner · BusyDots · EmptyState · Placeholder · Skeleton · Spinner · StatusDot · StatusIcon · Toast · Tooltip
- **forms/** Checkbox · ComboBox · Dropdown · FieldLabel · NumberField · ProgressBar · Radio · SearchField · Slider · Switch · TagInput · TextArea · TextField · VectorField
- **graph/** GraphNode · GraphPort · GraphWire · NodeCanvas · NodeSearch (+ `graphGeometry.js`: layout, wire path, type compatibility)
- **hud/** HoverRef (inline term → stat card on hover, nestable, pinnable) · ItemSlot (inventory / equipment slot) · StatBar (game meter with low/critical thresholds) · WorldMarker (world-pinned badge, clamps to screen edge)
- **inspector/** FileField · Inspector · PropertyGroup · PropertyRow
- **keys/** Button · FilterChip · Icon (Phosphor) · IconKey · Key · Keycap · SplitButton (action + ▾ menu of alternatives) · Toolbar
- **layout/** Breadcrumb · DocumentTabs · Group · Modal · Pager · Panel · Popover · ScrollArea · SegmentedTabs · Separator · Sheet · SpanTabs · Splitter
- **media/** AudioPlayer (bar + compact row) · PlayButton (state-showing latch key) · Scrubber (timeline / volume track) · VideoPlayer (overlay controls) — all driven by `useMedia.js`, which also simulates playback when there is no src
- **mobile/** AppBar · ChipRail · Composer · FormField · ListRow · ListSection · QuotaRow · SaveBar · SplitView · TabBar · TouchSheet (touch only)
- **palette/** CommandPalette · HotkeySheet (all shortcuts, built from the Keymap schema)
- **profiler/** FrameGraph (per-frame budget bars, linked range) · ZoneTimeline (Tracy-style thread lanes, zoom/pan/measure) — palette in `tokens/profiler.css`
- **settings/** SettingRow (schema-driven, typed) · SettingsPanel (typed pages, or custom pages with their own `content`, changed count, badge and search; `frameless` for a window body) · SettingList (ordered entries — servers, rules, language servers: drag/▲▼ reorder, switch, status line, inline editor) · SettingSection · SettingField · SettingStatus
- **sidebar/** DockSection · DockStack
- **timeline/** Timeline (keyframe dope sheet for the bottom dock)
- **viewport/** HudBar · HudKey · HudSelect · HudSep · MeasureLine · SelectionMarquee · TransformGizmo · TransformReadout · ViewGizmo · ViewportStats (scene overlays on HUD glass)
- **windows/** FloatingWindow

### Intentional additions
- `Key` is exposed as a public primitive (the gallery's `key()` recipe) so consumers can build latches and custom keys.
- `Button` is a semantic alias (primary/default/danger/ghost) over Key tones.
- `SplitButton` — two Keys of one tone a 1px seam apart with the inner corners squared: the main half runs the action, the ▾ half opens a MenuSheet of alternatives (merge methods, export formats). A pick that is a preference switches the main half.
- `FloatingWindow` — new concept (not in the original gallery): non-modal, draggable tool window over the viewport. Built from existing vocabulary — dock header, sheet surface, Modal footer strip.
- `FieldLabel`, `Panel` — the gallery's repeated caption/panel markup, named.
- The gallery's three `key()/keyB()/keyC()` forks are **unified** into one `Key`; ghost uses the `key()` values (hover 0.08, border 0.25) and the accent-hover fork `0.86/0.09` vs `0.86/0.1` is settled on `0.86/0.1`.

---

## CONTENT FUNDAMENTALS
- **Voice:** terse, technical, declarative. The app reports; it doesn't chat. No "we", rarely "you". Hints address the user implicitly: *"Select something in the viewport, or"*.
- **Casing:** Title Case for menu items and commands (*Save As…*, *Bake Lightmaps*, *Clear Baked Data*). Sentence case for messages (*Lightmaps are stale. Rebake before exporting this level.*). UPPERCASE only via CSS on 9px mono captions and badges — author them lowercase (*stale*, *baked*).
- **Ellipsis** `…` (single glyph) on items that open a dialog: *Open…*, *Export Package…*.
- **Object names** use engine style: `Bridge_A`, `Level_01.scene`, `water_caustics.wgsl:41` — set in mono when they're values.
- **Numbers are exact:** *2048 × 2048 · BC7 · 4.1 MB*, *96,512 tris*, *snap 1 m*. Middle dot `·` separates metadata; × for dimensions.
- **Status echoes** are lowercase verb phrases: *last: tool move*, *apply Bridge_A*.
- **Mixed values** are an em dash `—`; mixed text fields read *Mixed*. Never show the first object's value.
- **No emoji. No exclamation marks.** Errors state the fault and location: *Shader compile failed: water_caustics.wgsl:41*.

## VISUAL FOUNDATIONS
- **Colour:** near-black blue-grey neutrals (app ground `#0a0d0f`, not black). One accent, hue 200 (cyan-teal), **reserved for modal state** — open menu, hovered row, latched tool, focus, selection, live drag, dirty dot. Never decoration, never a resting surface. Semantic hues are fixed (danger 25, warn 75, ok 145); only L/C move. All colour is oklch; ask for a role token, never restate coordinates.
- **Active context:** the one surface that currently takes input — the focused window, or the open modal while it's shown. Only the active context lights up: accent states (selection, focus, latched tools) and red destructive keys. In an inactive context, selection falls back to a neutral highlight and destructive keys render as default keys, turning red only on hover. A surface that can never be the active context (taskbar, tray, dock tabs, status bar) never shows accent glow or red keys. The taskbar marks the focused window by holding its button down, with no cyan — it's a secondary affordance. The one signal it may carry is the warn-hue attention dot (`--attention-dot`, `--attention-glow`) on a background window that wants you; focusing the window clears it.
- **Shell windows** (`tokens/shell.css`): one title-bar layout for every OS window — app icon, title, split minimize/maximize key, separate close key, with the app's own menu bar (if any) beneath. 28px (`--h-os-titlebar`), deliberately taller than the 24px in-app `FloatingWindow` header so the two never read as the same thing. The focused window carries a 2px accent line with glow along its top edge; unfocused windows keep the line, unlit. Maximized: the maximize glyph becomes restore, frame edge and shadow drop, the line stays. Double-click the title bar toggles maximize. Dragging to a screen edge snaps: top maximizes, sides take a half, corners a quarter. System-modal prompts are fixed on screen and have no caption keys.
- **Taskbar:** icon mode by default — 40px bar (`--h-taskbar-tall`), one icon key per app: pinned-but-idle is a flat glyph, running is a raised key, the focused app's key is held down, multiple windows add a count. Pinned apps come first; a standard vertical divider separates them from running unpinned apps. Pin / unpin from the bottom of the hover drop-up. Names never sit on the bar; hovering opens a drop-up with the app name (single window), the window list (group), or "Open …" (idle pin). Labelled 30px Win95-style buttons remain as an alternative.
- **Tray:** sunken well at the right end of the taskbar — overflow ˄ (background apps), network, volume, battery, clock. Status meters are CSS-drawn (they show values), icons are Phosphor, and both reflect state (bars, mute ×, charge fill). Each opens a drop-up in the `StatusDetail` vocabulary; the key is held down while open. Scroll over volume to adjust. The clock opens a calendar: today outlined, selected day accent.
- **Notifications** (payload from `serialexp/cross-notifier`): toast = opaque sheet, fixed size (300×120, 12px padding; only the hovered front card grows to show the full message), 3px status bar (info neutral, success/warning/error from status tokens — never accent), optional 32px icon, title, 2-line message that expands on hover, mono source line, action keys (idle → stepped-dots loading → ✓ success flash then dismiss, or danger-tinted error that stays as retry). × appears only when there are actions; otherwise clicking the card dismisses. Toasts stack bottom-right above the tray: up to 4, 20px peek, 2% shrink, rear cards show only their edge and status bar, "N notifications total" past that. Expiry pauses while hovered; expired toasts move to the notification center (tray key with a count chip). The center is a right-hand panel: header with Clear All, chronological cards with time-ago, do-not-disturb (popups held, still stored). Exclusive notifications resolved elsewhere show "Resolved by …" and leave.
- **Shell motion:** the one exception to instant state change is location — minimize and restore zoom a stepped outline between the window and its taskbar button (`--os-zoom`, `--os-zoom-steps`). No fades, no content scaling.
- **Type:** IBM Plex Sans (UI) + IBM Plex Mono (numbers, shortcuts, captions, console). Tiny by design: nothing in the chrome exceeds 11.5px; body copy 12px. 9px mono uppercase tracked 0.14–0.18em for labels.
- **Carved text:** every chrome label has `0 -1px 0` dark shadow *above* the glyph — light from the top, text cut into the surface.
- **Two-line edges:** every horizontal boundary is a dark line with a light line directly beneath. A single border reads flat.
- **Depth vocabulary:** *raised* (keys: white-wash gradient face on a dark plinth, bright top inset), *sunken* (wells, chips, tracks: dark fill, inner top shadow, faint lit bottom edge), *floating* (sheets: deep drop shadow + top highlight + bottom shade). Badges are sunken ("stamped"), count bubbles raised ("arriving").
- **Press:** a key's face drops 2px into its plinth — travel comes from moving padding, never `transform`. Pressed = darker face, inner shadow replaces the highlight. Latched = held pressed + accent fill. Hover = brighter wash + brighter top line. Disabled = 45% opacity, no travel.
- **Corners:** 1px everywhere (a machined edge break). 2px for panels. 9px pills only for filter chips, tags, count bubble, switch. 4px+ collapses the look into soft-UI.
- **Backgrounds:** flat dark grounds; top-lit vertical two-stop gradients on every bar and face. App background has a faint 160° gradient. The viewport is a teal radial. No imagery, textures, or illustration in the chrome.
- **Transparency & blur:** sheets and tooltips specify `backdrop-filter` blur (22px / 14px) at ~0.96 opacity — visually negligible; skip it outside browsers.
- **Motion:** state changes are instant — no transitions on hover, press, open/close, selection, focus or docking; no tooltip delay. **One exception: scrolling.** Wheel, scrollbar drag and step keys settle to their target over `--scroll-settle` (220ms) with `--ease-scroll` (ease-out); new input retargets from the current position; the dragged thumb tracks the pointer directly; `prefers-reduced-motion` jumps. Keyboard selection that scrolls a row into view stays instant. Otherwise only three loops: spinner (0.75s), shimmer (1.1s), pulse dots (1.1s, 0.15s stagger). Indeterminate progress steps on a 120ms app tick.
- **Glow:** the only additive light — dirty dot, live splitter grip, drag insertion line (`0 0 5–7px` accent).
- **Layout:** fixed 26px menu bar and status bar, 24px toolbar keys, edge docks (186/216/148px, clamped while dragging) separated by 6px splitters. Dense: 21–22px rows, zebra at 1.6% white, 14px panel padding. Inspector rows are label-left/value-right on a 52px column — never label-above-field.
- **Focus:** two kinds. *Wells* (text, number, search, combo) take an accent border + 2px accent ring at 16% that *replaces* the lit bottom edge, on any focus — the caret is there. Invalid uses the danger ring. *Keys, toggles, chips, tabs, slider knob* draw `--focus-ring` (1px solid accent outline) `--focus-offset` 2px clear of the part — 1px for hollow keys packed in a strip, inset for tabs in a clipped bar — **only when focus arrived by keyboard** (`:focus-visible`); a click never leaves a ring. Outline, never a shadow, so the part's own depth is untouched. Lists and trees show focus as accent selection (neutral when unfocused), not a ring. Every Key with `onClick` is Tab-reachable: Enter clicks, Space drops the face on keydown and clicks on keyup. Radio groups are one Tab stop with arrow keys; Slider steps 0.01 (⇧ 0.1). Shared logic: `components/layout/focus.js`.
- **Command palette:** Ctrl+K / Ctrl+Shift+P opens `CommandPalette` near the top of the window — no dim, no animation, a transient sheet like a menu. Recent first, then by group; typing ranks by fuzzy match. Esc clears the query, then closes.
- **Docking:** every dock tab can be torn off. Drag a tab along its strip to reorder (source dims to 35%, 2px accent slot line); pull it 10px out of the strip and it becomes a `FloatingWindow` under the pointer. Dragging any panel window over a dock raises that dock above the windows: over the tab strip shows the slot line, over the body outlines it with *dock as tab*. The window goes 55% translucent while a target is live. Alt suppresses docking. Floating panels carry a ◧/◨ key that returns them to their last dock; the Window menu reopens closed panels in their home dock. Operation windows (a footer with Apply) are never dockable — and must look it: panel windows wear their title as a ⠿ tab chip on the opaque dock surface; operation windows are glass sheets with a plain title. Dragging an operation window over a dock refuses visibly: not-allowed cursor, the dock body sinks with *can't dock* and a reason, the status bar explains. The status bar narrates the drag: *release to dock in left · alt to float*.
- **Sidebar sections:** a dock holding more than one list is a `DockStack` of `DockSection`s — raised 22px header bars with two-line edges, mono caps title + count, ghost keys right, a recessed toolbar strip for search/scope, splitters between expanded sections. Never separate lists with bare caption text. Lists inside are `ListView`: selection is accent only in the focused list, a neutral held fill elsewhere. Different data sources are different dock tabs (Projects · Disk), each with its own search that filters only what you're looking at; hierarchical sources (filesystem) are a `Tree`, flat ones a `ListView`. `SearchField scopes` is only for one list searchable in several places.
- **Sheet placement — go where the space is:** anchored sheets (Dropdown, ComboBox, SearchField scope, MenuBar menus) open *below* with a 3px gap. If the sheet doesn't fit below and there's more room above, it opens *above* — same gap, same shadow, same item order (never reversed). If neither side fits, it takes the larger side and scrolls, capped 8px short of the window edge. Horizontally it's nudged to stay 8px inside the window. Submenus open right, flip left by the same rule, and slide up to stay on screen. Context menus open down-right of the cursor and flip up/left at edges so a corner stays on the cursor. Placement is decided on open (and on resize/scroll), never animated. Shared logic: `components/layout/placement.js` → `useSheetPlacement`.
- **Disabled rows (menus, lists, trees, options):** keep them visible so menus keep their shape — label `--ink-disabled`, tick/glyph/sub `--ink-disabled-glyph`, shortcut/arrow `--ink-disabled-key`. No hover fill, default cursor, clicks do nothing, submenus don't open, ↑/↓ skip them, never selectable. Say why with `reason` (row tooltip) when there is one. Hide an item instead only if it can never apply in the current context.
- **Row visuals:** lists and trees lead with a `Thumb` (via item `thumb`), not a bare glyph — image when the item has one, else a monogram on a hue hashed from the name, swatch for materials/layers, hatched slot while authoring. 14px in 22px rows, 26px in two-line rows; hard 1px edge + top highlight like AssetGrid tiles. One kind per list; image → monogram is the only mix. `Placeholder` is the larger static stand-in for images/text (Skeleton = loading).
- **Z-order:** content 3 · sticky bars 30–40 · floating windows 45 · sheets 50 · tooltips 60 · drag ghost 90.

## OVERLAY THEME
`tokens/overlay.css` is Forge retuned for UI drawn over a game: HUDs, pause menus, loot cards, in-game toasts. Same components, same token names; switch it on with `data-theme="overlay"` on the overlay's root. Explored on the Forge Overlay canvas (https://claude.ai/code/artifact/6b1d8611-e36d-42fc-865d-bd6a2655843f).
- **Ground:** none of its own; the game is the ground. Panels are chroma-0 smoked glass, `--surface-glass` at `--glass-a` 0.86 — the floor that keeps `--ink-caption` at 4.5:1 over a white sky, with or without blur. Every surface carries a dark outer rim and a lit inner edge (`--shadow-panel`, `--shadow-sheet`) so it separates from snow and cave alike.
- **Accent per title:** set `--accent` (and optionally `--glass-a`) on the same element as `data-theme`. Every accent-derived token is restated inside the theme, so it resolves from that element's values. Bone `#ede6d8` by default; pick a colour light enough for dark ink on it. Still modal state only. Latched keys keep a neutral pressed face with an accent rim and accent ink instead of an accent fill.
- **Scale:** text 11–30px (caption 11, meta 12, rows 14, body 15, new `--text-title` 18 and `--text-display` 30); rows and fields 34px, keys 36px, panel padding 16px.
- **Corners:** `--radius` 3px, `--radius-panel` 6px, pills fully round.
- **Text off a panel** (world markers, prompts, event log) uses the new `--lift` shadow instead of `--carve`.
- **Input prompts:** keycaps are the one light object on screen (`--kbd-face`, `--kbd-ink`, `--kbd-shadow`).
- **Kept from Forge:** depth vocabulary, two-line edges, 2px travel, instant state, semantic hues 25 / 75 / 145 (L/C lifted for bright scenes), Plex Sans + Mono, Phosphor.
- **Known gap:** some components hard-code colours and sizes instead of reading tokens — `Key`'s ghost and sunken tones and 11px default label, `StatBar`'s neutral fill, among others — so under this theme those parts keep Forge-tool values. Tokenizing them means rebuilding the component bundle (`_ds_bundle.js`).

## ICONOGRAPHY
- **Icon set: [Phosphor Icons](https://phosphoricons.com)** (MIT, `github.com/phosphor-icons/web`). The regular, bold and fill webfonts are vendored in `vendor/phosphor/` (`@phosphor-icons/web` 2.1.2: one woff2 and one stylesheet per weight, `LICENSE.txt`), and `tokens/icons.css` imports them, so linking `styles.css` is enough and no page fetches icons from a CDN (artifact pages block third-party stylesheets). A copy of Forge elsewhere — a design canvas, another project — must bring `vendor/phosphor/` along with `tokens/`. Use `<Icon name="…" />` in React or `<i class="ph ph-<name>"></i>` in HTML. Every component `glyph`/`icon` prop also takes a Phosphor name — `"folder-open"`, `"eye:fill"`, `"x:bold"` — sized to the surrounding text; a Unicode character still passes through unchanged. Never draw custom SVG icons and never use other icon sets; if Phosphor lacks an icon, choose the closest Phosphor icon.
- **Weights:** regular by default · `bold` at ≤ 11px (thin strokes vanish on dark grounds) · `fill` only for on/latched state (e.g. `eye` vs `eye` fill for visibility, `push-pin` when pinned). No thin, light or duotone.
- **Sizing:** `--icon-key` 14px in a 24px key · `--icon-key-sm` 12px in 17–20px keys · `--icon-row` 12px in rows · `--icon-empty` 24px for empty states in `#3f474e`. Icons inherit `currentColor` and take the same ink tokens as glyphs.
- **Meaning is stable:** `file` object/file · `stack` group · `cube-transparent` volume · `sun` light · `sparkle` spawn · `eye` visibility · `dots-six-vertical` drag grip · `sidebar-simple` / `rows` docks · `play` / `pause` / `arrow-counter-clockwise` media · `speaker-high` / `speaker-x` volume · `corners-out` fullscreen.
- **Unicode stays for text punctuation:** `…` `·` `×` `✓` `▸ ▾` (menu/tree disclosure), keycaps `⌘ ⇧ ⌥`. Live state meters (tray signal bars, battery fill, volume bars) stay CSS-drawn because they show values, not symbols.
- **Migration:** keys, buttons, toolbars, tool rail, status bar, docks, lists, trees, tabs, palette, search, banners, status icons, empty states, file dialog and media are on Phosphor. Remaining Unicode glyphs (menus, graph, viewport HUD, shell exploration) switch when touched; new work always uses Phosphor names.
- **No emoji. No logo** — the brand is the word FORGE in 9px mono caps, 0.18em, `#6f7982` (see `guidelines/brand-wordmark.html`). Do not draw a mark.


## Node graphs
One editor for every graph domain (materials, visual scripting, compositing) — the domain lives in the data, not the chrome.
- **Type = hue.** Port dot and wire share `--port-<type>`; filled = connected, hollow = open; only `exec` changes shape (arrowhead). Implicit conversions draw as a two-colour gradient wire. No type sits near the accent hue — cyan always means selection.
- **Category = header tint** (`--node-<category>`), low chroma so the carved title stays readable.
- **Layout is computed** (`layoutNode`) — 22px header and rows, fields grow rows (number/dropdown 28, slider 36). Never measure the DOM to place wires.
- Unwired inputs edit inline; wiring an input hides its field. Data inputs take one wire, outputs fan out; exec is the reverse.
- Canvas: wheel zoom at cursor, middle / Space / Alt drag pans, box select, drag-to-wire and pick-up re-plug, F / Home framing, minimap. Reroutes (double-click a wire) inherit their type from upstream and heal on delete. Add-node search (Tab, dbl-click empty, or drop a new wire on empty) lists only compatible nodes, shows short lists whole and searches long ones. Not yet: frames, subgraphs.
