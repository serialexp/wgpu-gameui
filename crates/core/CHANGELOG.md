# Changelog

## 0.10.0 (2026-12-30)

### BREAKING CHANGES

- feat!: forge banner, skeleton and slim progress bar
- fix(text)!: a full glyph atlas makes room instead of panicking
- perf(render)!: upload only a sprite atlas' new sprites, and compact one whose slots were reused
- fix(text)!: measuring text asks for its font, and font handles clone for free
- feat!: a list row keeps its focus and hover fade when others are inserted or moved
- fix(ui)!: a widget drawn under another no longer reacts to its clicks
- feat(theme)!: a theme colours the span tabs, asset grid, count bubble, viewport marks, scrollbar gutter and code editor
- feat(keys)!: a key can show a tooltip with its name and shortcut
- fix(lua)!: a click in a Lua UI reaches only the widget on top

### Features

- handles in their own ink, with a resolver for their text, ink and link
- a line's key in its own ink, and a glyph ink apart from the status
- a header can carry an image mark in place of its chip
- the renderer says when its text needs another frame
- a strip can be reached with Tab and driven by keys or a gamepad
- a slider and a checkbox can show that a selection disagrees

### Bug Fixes

- raise objc2-app-kit floor to 0.3.2 for safe AppKit calls
- measure text in the theme's font, and free a drag whose widget is gone
- a checkbox or filter chip under another widget no longer takes its click
- a horizontal HudBar draws its separators
- caption keys, file field keys and a low toggle's knob fit their row
- the debug report no longer flags shadows, floating windows and scrolled content

### Performance Improvements

- a badge's text makes one allocation fewer
- a layer stack made without a font system builds one, not one a layer

### Tests

- let text settle before comparing frames, and show the gallery's popover
- measure frame_render with every button moved
- the allocation counter builds without the bundled font
- ten GPU tests share one sRGB target to draw on and read back
- the dock panel's gallery cell hovers the tab named Hover in both themes
- split the widget gallery into a file per area

### Documentation

- report the window's state every frame, not on a resize

### Refactoring

- VStack and HStack are one Stack, and arranging measured children sizes each once
- arranging measured children sizes each in one place
- the six UI pipelines are built by one function
- split text.rs, and move the tests out of ui_context.rs and draw_list.rs

## 0.9.0 (2026-12-22)

### Features

- thin line rows on a rail, and a chip on headers
- run a family's rail through the lines between its items
- add an aligned horizontal_gradient quad
- analytic arcs (sdf-lines Phase 4)
- upstream snapshot, shared component manifest, and Rust gallery coverage against it
- a virtualised grid over a caller's columnar cells, sorted through a row permutation
- SQL, through tree-sitter-sequel; the theme inks float, field and storageclass captures
- support masked text inputs in TextInputOptions and Setting::text
- support a secondary chip on GroupItem

### Bug Fixes

- overlay keeps the DS's warm keycap

### Refactoring

- pure seed helpers that apply is built on

### Build

- move to Rust 1.99.1

## 0.8.1 (2026-12-11)

### Tests

- gate the premultiplied sampling test on headless
- narrow past the spare room in the natural-width test

## 0.8.0 (2026-12-11)

### Features

- section rule, section highlight and danger hint roles
- Forge section head with count, action key and description
- Forge page list with badges, Phosphor glyphs and a raised open row
- Forge setting rows with a glowing dot, dimmed unavailable rows and hidden settings
- a page of sections can end in the app's own rows
- a path setting with a browse key
- a browse key's tooltip and a can_browse hook
- SettingStatus, a status line for custom pages
- a line of keys per row and custom-row tooltips
- add SettingField, a labelled field for list editors
- add SettingList, an ordered list edited in place
- add the OS window title bar
- widen a choice until its labels fit
- a status sheet of several details, and an icon-text status part

### Bug Fixes

- only budget hinted upgrades from Scalable tiles
- don't cut a label a rounding error too wide for its room
- store sprites premultiplied so scaled edges keep their colour

### Performance Improvements

- reuse cached MSDF tiles while scaling and budget hinted upgrades

## 0.7.1 (2026-12-03)

### Features

- clamp wrapped text to a number of lines with an ellipsis

## 0.7.0 (2026-11-30)

### BREAKING CHANGES

- feat(text)!: figures — tabular and proportional digits
- chore(deps)!: wgpu 24 → 30
- feat(group-list)!: items that fold nested rows, a tree rail, chips in any tone
- feat(nav)!: shoulders and Ctrl+Tab switch tabs
- feat(settings)!: schema-driven settings view and window

### Features

- text roles and the theme's role table
- centre a styled block in its own face and line box
- the complete role set for gameui's text sites
- panel_radius — Panel and Group corners come from the theme
- Overlay's geometry and colour tokens drive the widgets
- wells and keys take their padding from the theme
- glass panels carry the design's full shadow stack
- KeyPrompt, the light input-prompt keycap; dropdown gets the shadow stack
- say where tab chips, the search field and the page scroll are
- let custom pages title sections and reach the theme
- reveal a custom row from outside and report the page pane

### Bug Fixes

- focusing a field no longer rounds its value
- derive Default for Panel
- overlay key faces are a translucent sheen over the panel, accent/danger keys get their own highlight
- make a lost surface again rather than reconfigure it
- stride uniform arena slots within the adapter offset alignment

### Tests

- the alternating-runs test draws its labels on the target

### Documentation

- don't link the private reserve from themed

### Styles

- collapse the nested if clippy flags
- cargo fmt across gameui core
- rustfmt the uniform arena alignment

## 0.6.0 (2026-11-19)

### BREAKING CHANGES

- refactor!: split into a workspace with crates/core and crates/media
- video phase 1 — sprites updated in place, YUV sprites, full screen
- feat(core)!: draw-call batching
- feat(icons)!: every Phosphor icon, generated from its stylesheet
- perf!: hold a text block's content as shared TextContent, not String
- fix(text)!: a double click picks the character drawn under the pointer
- feat(theme)!: Overlay, a neutral smoked-glass theme, is the default
- feat(theme)!: a selection token for selected and highlighted rows
- feat(theme)!: knob and held-accent tokens; widgets stop hard-coding Forge

### Features

- transform gizmo seen through a perspective camera
- add stepped timelines and observation markers
- ListView rows can show a Thumb monogram
- video phases 3 and 4 — sound and the player widgets
- a code editor widget in a new crate, wgpu-gameui-code
- row action keys and multi-selection
- select an item with the held accent chip
- a fitted trend line with a legend entry and label
- pointer sense, and every pushed layer blocks the scene under it
- a trend fitted to a range of bars, not drawn before it
- scripted UI scenarios, one host input mapping, Forge cursors
- the mouse wheel scrolls a textarea
- a host can hand over the text of blocks it never drew
- diagnostics and completion in the code editor
- wrapping tags, Backspace removes the last, a kept field
- error and off tones
- a text input that wears the error ring
- keep the last frame and compare the next with it, stage by stage
- draw a list whose places are unchanged from the plan kept for it
- take the boxes of units that did not move from the last plan
- DrawList::append draws a recorded list again as part of another
- DrawList::append_translated places a recorded list with an offset and a clip
- DrawList::difference names the first record two lists differ in
- DrawList::heap_bytes counts what a list's buffers reserved
- lists that report their edits skip the frame comparison
- places keep their records on the GPU and upload only what changed
- prepared text, shaped once and laid out at any width
- a dock tab can carry a changed dot
- a field can be set in its own font, and in the theme's
- a prompt can set its field in mono
- a frame can be drawn without its close key
- widgets drawn through UiContext can ask for a pointer shape
- undo and redo, a run of typing or deleting at a time

### Bug Fixes

- a press stays with the layer it began on until released
- keep the caret on the stop a click or arrow put it on
- the IME caret rect is on screen, through the list's transform
- opening again empty no longer leaves the caret past the end
- a block of spans measures as the text it draws
- measure a tag in the font its chip draws it in
- measure the culling viewport in logical px, not divided by the scale twice
- build without the icon font warning-free
- snap underlines with floor(x + 0.5) so they move with whole-pixel translations
- store a clip that shows nothing at the origin, however it was reached
- Up/Down on the first/last line go to the text's start/end
- a compaction that moved nothing changes nothing
- the layout cache counts its layouts' share of its tables
- text without a width is aligned within its widest line
- an edit under a held button ends the drag, so its anchor can't pass the text
- an ellipsized block shows a hard line break as a space
- an x label the same as its neighbour's is left out
- a password field keeps its text off the clipboard, and can be forgotten
- refuse a renderer built for another colour space

### Performance Improvements

- order a list of one batch key without the grid
- read carets and hit tests from the layout text is drawn with
- place only the glyphs that can show inside a block's clip
- lay a long text out from its last version's paragraphs
- find carets by line, hash layout lookups with Fx
- cut an ellipsized line from its cached unwrapped layout
- draw MSDF glyphs and icons as instances of the unit quad
- pack the MSDF glyph instance into 64 bytes
- lay out a multi-line field per paragraph, only those in view
- hash the layout cache and glyph atlas lookups with Fx
- bound a glyph quad once instead of as two triangles
- look a cached layout up with one hash per level
- tune the draw-order grid's cell to the list
- share the empty range lists of a plain text block
- hash the per-glyph font-key lookup with Fx
- skip the shadow and glow sweeps for blocks that have neither
- keep a block's clip and effects once, not in every glyph placement
- bound untransformed chrome from its two corner values per axis
- place only the glyphs that can reach the target
- no libm calls or repeated conversions per glyph quad
- round without libm and reuse the last glyph's font key and sizing
- keep only the records that changed, and rest after a comparison gives up
- reuse prepared text for blocks unchanged since the last frame
- patch a changed list's records where its ancestors placed them
- keep lists only at the root and at nodes that clip
- push an analytic run once in append_translated
- count only passes that shape, and measure what kept shaping costs
- an ellipsized label that fits is shaped once
- text nodes keep their shaping, within a byte budget
- a changed prepared text reuses its buffer, and measuring makes no layout
- a tint or a span or range colour change is a look
- a list drawn without a paint stream keeps its place
- a placed log keeps a piece's numbers that are not zero, packed
- the glyph atlas lookup holds the tile itself
- bound an upright glyph quad from two corners
- a unit nothing that changed reaches keeps the order it had
- compare each frame with the last by default
- an edit to a prepared text shapes only the paragraphs it changed

### Tests

- ordered_paint_stress draws its barriers as triangle strips
- count shaping passes, bench a focused field, pin its caret
- sample the Phosphor icons instead of drawing all of them
- frame oracle and stage counters for the frame-reuse design
- pixel frame oracle and comparison-cost bench for the frame-reuse design
- the test targets build and pass without default features
- measure a warmed frame again when an icon font arrives
- a disabled toggle and slider are dimmed like the rest
- render in Overlay and Forge, with a theme switch on the index

### Documentation

- fix unresolved and private intra-doc links
- usage docs on the types users see, and a doc check in the gate
- one long paragraph edited in place, through the fork

### Refactoring

- name the Forge theme and chrome as constructors

