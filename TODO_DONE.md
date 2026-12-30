# wgpu-gameui — done

The record of everything crossed off [TODO.md](TODO.md): what landed, and the
API that closed it. Split out of `TODO.md` on 2026-09-29 so the backlog is only
what is still open. Order follows the backlog — the thematic sections first,
then the dated batches in the order they were written.

---

## No source file over 5,000 lines (2026-12-30)

- [x] **P2 — Split the largest source files.** Nothing changed in the API or in
      what is drawn (all 1000 gallery images came out identical).
      - `text.rs` keeps the text system; its parts are in `text/` (`fonts`,
        `block`, `measure`, `caret`, `placement`, `instance`, `atlas_texture`).
      - `ui_context.rs` and `widgets/draw_list.rs` keep their code; their tests
        moved to `ui_context/tests.rs` and `widgets/draw_list/tests.rs`.
      - The Lua bindings register per area, in `bindings/{state,text,shapes,…}.rs`.
      - The gallery is `tests/widget_gallery/`, one file per area; `main.rs`
        holds the render test and the sections that share its state.

## Forge web: Timeline paints its lanes (2026-12-30)

- [x] **Timeline rig whole-view jumps.** The lanes are one canvas
      (`timeline/lanes.ts`: `createLanePainter`, `keyAt`) over windowed rows,
      covering the view and a margin. Mount went from 76 to 16 ms, jumps from
      50–65 to 6 ms, a drop from 8 to 2 ms. Runs of evenly spaced keys are
      stamped as strips, so a key on every px costs 4 ms per drag step, not 50.
      Tests use `data-tl-lane` and a position instead of `data-key`.
- [x] **Timeline's keyboard path to single keys**, with a live region: ↑ ↓
      choose a track, `,` `.` step through its keys, Enter selects, K adds,
      Alt+arrows move keys and open or close a group.
- [x] **Theme switch over a heavy page**: 33 to 15 ms, from the same change.

## Forge web: HotkeySheet draws only what is in view (2026-12-30)

- [x] **HotkeySheet at 2 000 rows** took 104 ms to open and 70 ms to filter;
      now 8 and 6 ms. The groups stand in computed columns, balanced like CSS
      columns (`balanceColumns`, `columnFit` in `foundation/columns.ts`), and
      mount only their rows in view. `foundation/virtual.ts` gained
      `createViewport` and `createMeasuredHeights`, which the window and the
      measured offsets are now built from. Find-in-page misses rows out of
      view, which Bart accepted.

## `rust_h264` without a patch (2026-12-30)

- [x] **Offer the `rust_h264` chroma DC fix upstream.** Not needed: upstream
      fixed it in 0.5.0. `wgpu-gameui-media` uses 0.6.1 from crates.io and
      the `[patch.crates-io]` entry is gone, so an app no longer has to repeat
      it. Pictures still match ffmpeg's to the bit.

## A clean debug report for the gallery (2026-12-28)

- [x] **Clear the gallery's debug-report problems.** 417 in Overlay and 300 in
      Forge; what is left is `text_ellipsized`, which only informs.
      Widget bugs it had found: a horizontal `HudBar` never drew its
      separators; in Overlay the caption keys were taller than the title strip
      and `FileField`'s keys than its well; a `Toggle` in a low row kept a
      full-size knob; `TransformGizmo::bounds` left out arms that perspective
      lengthens; a broken bar painted segments it doesn't show; the timeline
      drew markers past its lanes. `SurfacePainter` skips backgrounds, borders
      and lines a theme leaves out. What the report learned:
      `DebugNode::body` is what an element takes up, without shadows and
      glows; `DrawList::push_debug_region` opens a scope that may stay empty;
      `DrawList::push_debug_floating` one that may cover its neighbours (a
      window, a tip); content past a viewport is no problem; an element set in
      from the others isn't misaligned. `ScrollView` and `List` are regions,
      and each `SettingList` row and toolbar tool has a scope.
- [x] **P3 — Outset lips count as overflow in the debug report.** They are
      shadows, so they are not part of `DebugNode::body`.

## Damaged videos and memory (2026-12-28)

- [x] **A damaged index could exhaust memory inside `re_mp4`.** `index.rs`
      looks over the boxes before `re_mp4` reads them: a box running past the
      one it is in is `Damaged`, and an index of more than 128 MB or eight
      million samples (some twenty hours at 60 pictures a second) is
      `Unsupported`. The counts that did it were `stsz` with one size for
      all samples and `trun` with nothing per sample, which `re_mp4` lists
      without anything in the file to back them.
- [x] **Carry the `rust_h264` chroma DC fix.** Was in already, as a patch in
      the root `Cargo.toml`; offering it upstream stays open.

## Video sound that comes back, and doesn't click (2026-12-28)

- [x] **Reopen the device.** A stream that fails is opened again on what is
      then the default output, for about eight seconds and then at each play
      or seek; the sound goes on from where the picture has got to.
      `Player::sound_error` is `None` again once it does. Errors that leave
      the stream playing (a gap, a refused priority, a stream `cpal` moved
      itself) are ignored.
- [x] **Pause, seek and a new speed cut the sound.** What was playing fades
      out over 10 ms, and the stream pauses once that has been heard.

## Full screen without a resize (2026-12-28)

- [x] **Full screen could wait forever for a window that never changes.** The
      app reports the window's state to `FullscreenState::set_window_fullscreen`
      every frame now, not when it is resized: winit's `fullscreen()` comes
      right on every platform, also for a window already the screen's size,
      which changes without a resize. No timer, and no change to the state
      itself. An app that still reports on a resize only (agent-ui's desktop)
      needs to move the call.

## Clicks in a Lua UI (2026-12-28)

- [x] **P2 — Give the Lua host an interaction scene.** A press reaches only
      the widget drawn on top, also under windows, modals, popups and a mod's
      virtual context. `UiHost` keeps a `UiScene` for the screen and one per
      offscreen `screen_handle` (dropped after 600 frames undrawn); a host
      calling `enter` itself owns `UiScene`s, begins and ends them around the
      frame and hands one over with `set_scene`. `UiHost::end_focus_frame`
      takes the `LayerStack`. Of ranked modals only the winner keeps presses
      from what is below. `UiIsMouseInRect` is a question
      (`Sensor::pointer_over`): it takes the pointer from nothing, so a row
      stays hovered over its own key. A widget is idle in its first frame.
      Core gained `Sensor::open_area`/`close_area`,
      `InteractionScene::block_below` and `UiContext::active_layer`.
      `UiTextButton` with input disabled is drawn now; it used to vanish.

## Colours widgets drew on their own (2026-12-28)

- [x] **P2 — The last widgets that hard-code Forge**, with the `SpanTabs`,
      `NumberInput`, Table, Tree and docked scrollbar items. They draw with
      the theme now: new `ChromeTheme` families `span_tabs`
      (`SpanTabsChrome`), `asset_grid` (`AssetGridChrome`), `count_bubble`
      (`CountBubbleChrome`) and `viewport_marks` (`ViewportMarksChrome`, for
      `ViewGizmo`, `TransformReadout` and `MeasureLine`), each with a
      `StyleOverlay` setter and a `StyleResolver` getter; the docked gutter in
      `ScrollbarChrome` (`gutter`, `gutter_edges`, `channel_shadow`), with
      Forge's `ScrollArea` values and hollow step keys;
      `StyleKey::ChartSeries` (`ScatterPlot`'s default) and
      `StyleKey::ActionHover` (Tree's inline actions). Table's rows use
      `RowHover` and `RowZebra`, the number stepper's line `InputBorder`.
      `CodeEditor::theme` is an `Option<CodeTheme>`: `None` takes the colours
      from the app's theme (`CodeTheme::from_styles`).
      `widgets/theme_reach_tests.rs` gives each value a marker colour and
      looks for it in what the widget drew. Still their own: the semantic hues
      (badge tones, `StatusDot`, `Severity::accent`, the file dialog's folder)
      and plain black shade lines.

## `SpanTabs` from the keyboard and a gamepad (2026-12-28)

- [x] **`SpanTabs` takes focus** with `SpanTabs::draw_focusable(rect, active,
      id, ctx)`: one stop of the Tab ring, its ring on the open tab. Left and
      Right pick the next enabled tab, round the ends; Home and End the first
      and last, as in Forge. `draw` stays the pointer-only way for code
      without a `DrawContext`. The settings view's choices use it, which gives
      them Home and End.

## Key tooltips (2026-12-28)

- [x] **P3 — Key tooltips.** `IconKey::draw_with_tooltip(rect, hint, ctx)`
      shows a `TooltipHint` (label, shortcut, side) while the pointer rests on
      the key, disabled or not, or while it has the keyboard focus.
      `DrawContext::tooltip(rect, id, hint)` does it for any other widget. The
      hint lands in a caller-owned `HintState`, attached with
      `DrawContext::with_hints`; `UiState::hints` is the one the verbs use, and
      the host paints it with `HintState::draw_into_layers`. Dock header keys
      are `DockAction`s now (icon, label, shortcut) instead of bare icons, the
      search field's clear key says "Clear", and the caption keys "Minimise",
      "Maximise" / "Restore" and "Close".

## One font system for a `LayerStack` (2026-12-28)

- [x] **P2 — A `LayerStack::new()` scanned the system fonts for every layer it
      pushed.** `new()` makes one font system, which its base list and every
      layer share. Hosts with a renderer still pass the renderer's to
      `with_font_system`.

## Mixed Slider and Checkbox (2026-12-28)

- [x] **P2 — Mixed Slider and Checkbox** for a selection that disagrees.
      `Slider::mixed(true)`: a bare track, "—" for the value, and no drag,
      keys or focus. `Checkbox::mixed(true)`: a raised neutral box with a dash;
      a click still reports, and the caller picks the value. The gallery's
      three-object Inspector uses both.

## Finished items cleared out of the backlog (moved 2026-12-28)

Done earlier, but left in `TODO.md`; under the heading each one had there.

### Video phase 3 follow-ups (review, 2026-10-16)

- [x] **agent-ui needs the media profile lines.** `[profile.dev.package]`
      only applies at the workspace root: an app using `wgpu-gameui-media`
      should copy gameui's `opt-level = 3` for `wsola`, `rubato`, `realfft`
      and `rustfft`, or a debug build may not stretch sound in real time.
      (Done in agent-ui's root `Cargo.toml`, with `rust_h264` and
      `symphonia-codec-aac`.)

### 2026-09-25 — Sidebar pieces (Forge `components/sidebar`, for agent-ui)

- [x] **P2 — Ellipsis shapes the full text twice.** Done 2026-10-22 (Phase 3
  of `docs/design/shared-text-layout.md`): the cut is read from the cached
  unwrapped layout the measure uses, and a right-to-left label is cut to its
  start (it kept its end and overflowed). It was: on a miss, an ellipsized
  block's natural width is shaped by the measurer, and `ellipsis_cut` shapes
  the full content again to find the cut.
- [x] **P2 — Caret, cursor and visual layouts shape on their own.** Done
  2026-10-21 (Phase 1 of `docs/design/shared-text-layout.md`): carets and
  visual glyphs are read from the cached layout a block is drawn with, and
  the multi-line IME caret is on the composition's line. It was:
  `text_caret_layout`, `text_cursor_positions` and `text_visual_layout` build
  their own `Buffer` every call rather than using the shared layouts; a
  large text input reshapes its whole content for each of them. Planned in
  `docs/design/shared-text-layout.md`, with a bug found on the way: a
  multi-line field composing with the IME puts its caret on the first line.
  (The other, line starts found by `\n` only, is fixed: `text::line_starts`.)
- [x] **P3 — No caret affinity at a direction boundary.** Done 2026-10-22:
  a single-line field keeps the x of the stop its caret stands at, set by
  the click, drag or Left/Right that put it there, and draws the caret and
  starts the next arrow from it (`TextInput::caret_at`). Multi-line fields
  still draw a logical caret (see the design doc's "Behaviour kept"). It
  was: Where
  left-to-right and right-to-left text meet, one byte has two caret stops
  (the end of one run, the start of the other), and `visual_caret_pos`
  always draws the leftmost. A click on the other one (found by Codex,
  2026-10-21: `"abגד"`, a click near x=40 picks byte 2 and the caret is
  drawn at x=20) puts the right byte in the field but the caret away from
  the pointer, as arrowing onto it does. The field would keep which stop it
  stands at with its byte, set by the click or the arrow that put it there.
- [x] **P2 — Text places glyphs outside its clip.** Done 2026-10-21:
  `text_prep::glyphs_in_clip` finds the lines that can reach into a block's
  clip and `append_placements` skips glyphs that can't; the focused
  5,000-line field's idle frame went from 39 ms to 1.3 ms. It was:
  `text::append_placements`
  places, orders and uploads a quad for every glyph of a block and leaves
  the clip to the shader, so a focused 5,000-line field spends 40 ms a frame
  on ~250K glyphs to show a screenful (sampled 2026-10-21, see "Phase 1
  numbers" in `docs/design/shared-text-layout.md`). Skip the lines wholly
  outside the clip (lines are sorted by `top`, so a binary search finds the
  first in view).
- [x] **P3 — A glyph uploads six fat vertices.** Done 2026-10-22: MSDF
  text and icons draw as instances of the shared unit quad, like the other
  instanced pipelines. A glyph is one packed 64-byte `MsdfInstance` (its
  corner and edges, clip, tile in atlas texels, 8-bit fill and outline, and
  f16 effect parameters), and `ui_msdf.wgsl` places the corner. It was: A sample of the focused
  5,000-line field's idle frame (2026-10-21, with the clip culling in) has
  `Queue::write_buffer` copying about a sixth of the frame's samples. It
  uploads only what the frame draws (`RenderStats::buffer_bytes_uploaded`:
  about 1 MB at 500 lines and at 5,000, for a screenful), but each glyph is
  six `MsdfVertex`es of 88 bytes, of which only position and uv differ: 528
  bytes a glyph. One instance a glyph (its rect, uv rect, fill, clip,
  outline) would be about a sixth of that, and a sixth of the vertex
  building in `append_placements`. Changes the MSDF pipeline and shader;
  for Bart to decide.

### Learned from gpui (compared with ~/Projects/gpuix, 2026-10-08)

- [x] **P2 — Skip ordering a list of one key.** Done 2026-10-21: units
      of one key stay out of the grid until a second key arrives; the
      polyline encodes in 0.75 ms (was 1.11, paint order 0.48), see the
      note in `docs/design/draw-call-batching.md`. It was: When every unit of a list
      has the same batch key, ordering can't change anything: the units
      draw as one batch, in paint order. The plan still boxes
      and orders each unit, which costs a 10k-segment polyline about 0.6 ms
      to encode over paint order (`batching/polyline`, 2026-10-16). The
      boxes are still needed to cull; the grid isn't.
- [x] **P1 — `List` with measured row heights and an item-anchored scroll
      position.** Done (739f9bf; agent-ui ed19404), see
      `docs/design/measured-row-heights.md`. It was: `List` only handles fixed row heights. gpui's list keeps
      its position as "item N, this far into it" instead of a pixel offset,
      so when rows above the view change height nothing moves and nothing
      needs correcting. agent-ui's transcript already measures rows, but
      keeps a pixel offset and corrects it on every change (`hold` /
      `reading` in `crates/desktop/src/transcript_pane.rs`). Moving that
      measuring into `List`, with gpui's anchor, would serve both.
- [x] **P2 — One text layout for drawing, caret and hit testing.** gpui
      shapes a string once and uses that layout to draw it, place the caret
      and map a click to a character. gameui's text widgets shape separately
      for each. gpui also caches per line, so typing in a long field
      reshapes only the edited line. (Related: "Ellipsis shapes the full
      text twice" and "A `TextBlock` costs 3 heap allocations" above; gpui
      keeps short strings inline and shares long ones, which is its answer
      to the second.) 2026-10-21: one layout for all of them is done (Phase 1
      of `docs/design/shared-text-layout.md`); caching per line is its
      Phase 2, for Bart to decide on the numbers there. 2026-10-21: Phase 2
      is done as paragraphs taken from the previous layout rather than kept
      one by one; a 5,000-line keystroke shapes the paragraph typed in.

## Widgets under other widgets (2026-12-28)

- [x] **P2 — Resolve every widget through the interaction scene.** A click on
      something drawn over a widget, on the same layer, no longer reaches the
      widget too. Each widget that takes a `DrawContext` draws in an area:
      `DrawContext::area(rect, |ctx| …)`, public for an application's own
      widgets, with `Sensor::area` for code that takes a `DrawList` and an
      `InputState`. `UiContext`'s tabs, lists, tables, scrolls and hit zones,
      the settings view and `CodeEditor` do the same. With a scene attached, a
      widget takes no pointer input in the first frame it is drawn, and
      `UiContext::hit_zone_at` takes `&mut self`. Phase 4 of
      `docs/design/pointer-sense.md`.

## Forge web: CodeEditor and very large texts (2026-12-28)

- [x] **CodeEditor asks before it opens a text past 5 000 000 characters or
      150 000 lines** (Bart's call). Its rows are virtualised, but the
      browser's own cost of editing the full-text `<textarea>` grows with the
      document. In place of the editor it shows the text's size and "Open
      anyway"; nothing is tokenized or laid out before that. Not built: a
      textarea holding only the lines near the view, or a line-per-row surface
      with its own selection and input.
- [x] **A very long line froze CodeEditor and CodeView**: a 0.5 MB line
      (minified code) took about a second per keystroke, as each token was an
      element. A line past `LONG_LINE` (10 000 characters) is plain text in
      pieces of that length now, and takes 55 ms.

## Animation IDs and lifecycle (2026-12-28)

- [x] **P1 — Harden animation IDs and lifecycle.** A transition belongs to an
      `AnimId { kind, widget }`, so an id drawn as another kind of widget
      starts at rest. `UiContext::keyed(key, |ui| …)` counts a list row's ids
      from its key: focus, hover and fades stay with the row when others are
      inserted, removed or reordered; `WidgetId::child` makes such an id by
      hand, and `Tabs` gives each tab one. Two widgets that animate as one id
      in a frame are in `AnimationState::duplicates()` and warned about once.
      `cancel(widget)` and `cancel_all()` drop transitions. No generations: a
      transition not drawn for one frame is dropped, which covers what they
      were for. The `animation` benchmark takes 28 % (100 widgets) to 47 %
      (10 000) less time than before.

## Sprite atlas uploads and `frame_render` (2026-12-28)

- [x] **`frame_render` measured again**: the September slowdown (1000 buttons
      ≈ 30 ms, 10k ≈ 950 ms) is gone. On the RX 7900 XTX, on a busy machine,
      100 / 1000 / 10k buttons take 47 µs / 134 µs / 290 µs for the same list
      again, which keeps most of the frame before. The new
      `frame_render_moved`, in which every button moves every frame and nothing
      is kept, takes 161 µs / 569 µs / 4.4 ms.
- [x] **A sprite added to a shared atlas uploaded the whole atlas.** Now only
      its cell is written: `SpriteAtlas::take_upload` answers
      `AtlasUpload::{Nothing, Sprites, Everything}` (in place of `take_dirty`),
      and `build_cell` makes one sprite's pixels. Unloading uploads nothing;
      growing and compacting still upload everything.
- [x] **`compact_atlas` did nothing once every unloaded sprite's slot had been
      used again**, so an app that loads and unloads in turn filled its atlas
      for good. It goes by whether a sprite was removed since the last packing.

## Text settling after a scale animation (2026-12-28)

- [x] **Nothing asked for the frames in which text settles.** A glyph drawn
      scaled gets its hinted tile a few a frame once it rests, so a host that
      drew only on changes could show sharp and soft letters side by side.
      `UiRenderer::frame_result()` is a `UiFrameResult` that asks for the next
      frame while some are left; the host merges it into the UI's own after
      its render calls. The designer, `event_driven_ui` and `retained_window`
      do. Test: `the_renderer_asks_for_frames_until_its_text_has_settled`.

## Font handles and measuring (2026-12-28)

- [x] **`DrawList::measure_text` is gone.** It measured in the default font,
      so text drawn in a theme's font got the wrong width.
      `measure_text_with_font` asks for the font; the Lua host's `UiFontHeight`
      and `UiTextEllipsis` were the last callers outside tests.
- [x] **Cloning a `FontHandle` allocated**, once for every block of text. Its
      name is an `Arc<str>` now, so building a block from shared text
      allocates nothing.

## Full glyph atlas, stuck drags, text widths, CI (2026-12-28)

- [x] **A full glyph atlas panicked.** Found in a read-through, not from the
      backlog: at the device's largest texture, the next new glyph panicked.
      Now the atlas makes room: it keeps the tiles the frame uses and the most
      recently used others (up to half its area), packs them again and places
      the frame's text once more. A glyph that still doesn't fit is drawn from
      another size's tile, or left out, with one logged warning.
      `MsdfGlyphAtlas::{begin_frame, evict_stale, take_overflow, generation}`;
      `cached` and `cached_any` take `&mut self`. Text kept from an earlier
      frame is prepared again when tiles moved. Tests: `render/msdf_atlas.rs`,
      `text_prep_tests.rs`, and the GPU test
      `full_glyph_atlases_draw_what_roomy_ones_do`.
- [x] **A drag capture outlived a widget that stopped drawing**, so nothing
      else could be dragged. `DragCapture::begin_frame(&input)` drops a capture
      still held after a whole frame with every button up;
      `UiState::begin_frame` calls it. A host with its own `DragCapture` calls
      it once per frame (the Lua host, the designer and `hello_ui` do).
- [x] **Widgets measured text in the default font and drew it in the theme's.**
      About 30 callers (tabs, table, breadcrumb, pager, popover, tooltip,
      context menu, status bar, radio, badge keycap and others) now measure
      with `measure_text_with_font` in the font they draw. Tests:
      `widgets/theme_font_tests.rs`, with a mono theme font.
- [x] **CI ran the tests only when publishing.** `.gothab/workflows/test.yml`
      runs the Rust checks and the web types and tests on every push to `main`
      and on pull requests.
- [x] **Two ignored GPU tests failed on every machine**
      (`batches_draw_the_same_pixels_as_paint_order`,
      `the_glyph_atlas_growing_between_frames`). The renderer was right: text
      whose glyphs have a scalable tile gets its hinted ones over a few
      frames, and the tests compared the first of them. `batch_order` draws
      until the text settles; the atlas test runs where every glyph is hinted.
- [x] **The gallery's Popover cell had no popover in it.** Its bounds were a
      fixed 600 px high, so once the section sat further down, the sheet was
      moved up into another one.
- [x] **Already gone when checked**: the `block` 0.1.6 future-incompat warning
      (no longer in `Cargo.lock`), and whole-atlas uploads for a new glyph.

## DataGrid, for agent-ui's Data tab (2026-12-19)

- [x] **A grid over a query result that never turns it into strings.**
      **Done 2026-12-19**, new rather than from the backlog
      (agent-ui's `docs/design/data-tab.md`, Phase 3). `DataGrid` draws a
      `GridData` (the caller's own cell storage: `cell` writes one cell into a
      reused `String`), with `DataGridState` keeping the scroll, the widths,
      the sort and the selection. Rows and columns are both virtualised;
      widths come once per result from the header and the first
      `WIDTH_SAMPLE` rows; sorting (a header click: ascending, descending,
      off; NULLs last) is a row permutation made once per change; the arrow
      keys move the selected cell (`with_keyboard`); an empty result keeps
      its columns under "0 rows" (`with_empty_hint`). `DataGridOutput`
      counts the cells drawn, sampled and compared, which the tests assert at
      10 000 × 20 and 200 columns. ✓ and ✗ are drawn as shapes
      (`glyphs::check_mark`, `cross_mark`): the mono fonts draw U+2713 as a
      radical sign. Gallery: Data › DataGrid.

## Forge web: keyboard gaps closed for agent-ui (2026-12-18, `docs/design/forge-web.md` Phase 4)

- [x] **TabBar had `role="tablist"` but no arrow keys.** **Done 2026-12-18**
      (`0a00917`), as a port deviation agent-ui's bottom bar needed: the
      arrows along the bar (Up/Down on a rail) move focus with wrap-around,
      Home and End go to the ends. Test: `mobile/Mobile.test.tsx`.
- [x] **No focus ring on AppBar's cells or ListRow.** **Done 2026-12-18**
      (`0a00917`): both draw `useFocusRing`'s inset ring. ListSection's fold
      row and Composer's meter are still open in `TODO.md`.
- [x] **TouchSheet focused nothing on open.** **Done 2026-12-18**
      (`0a00917`): the dialog (`tabIndex=-1`) takes focus as it mounts,
      without scrolling. The focus trap is still open in `TODO.md`.

## Forge web: SettingsPanel's broad search (2026-12-18, `docs/design/forge-web.md`)

- [x] **A search matching every setting took about 430 ms** at 2 000
      settings: every result row was mounted with its control. **Done
      2026-12-18**, option (a). The page body and the search results are
      windowed over measured rows (`createMeasuredOffsets`, mounted by
      `createOrderedRows` so the focused row keeps its focus while scrolled
      away): 16–18 ms at 2 000 settings, 17–24 ms at 10 000, 13–14 rows
      mounted. Tests: `settings/Settings.test.tsx` ("at scale"),
      `settings/SettingsPanel.browser.test.tsx`.

## Forge web: port bugs (2026-12-18, `docs/design/forge-web.md`)

- [x] **A Key in a Modal or Sheet never showed its pressed state.** Surfaces
      stopped mousedown (and Modal's Escape) with native listeners, which run
      before Solid's delegated handlers, so every press inside was swallowed:
      no Key press travel in dialogs, menus, drop-ups or title keys, no Slider
      drag in a Modal, no inner Escape handler. **Done 2026-12-18.**
      `stopAtSurface(e)` (`foundation/surface.ts`) called from the surfaces'
      delegated `onMouseDown`/`onKeyDown` stops after the inner handlers and
      before outer and window listeners, as React's root listener does
      (package README, "Stopping an event at a surface"). Tests:
      `foundation/surfaces.test.tsx`.

## SDF lines, Phase 4: arcs (2026-12-14, `docs/design/sdf-lines.md`)

- [x] **Arcs (sdf-lines Phase 4).** `stroked_arc` and transformed
      `circle_outline` tessellated into hard-edged soup. **Done 2026-12-14.**
      Analytic kind 4 (`ArcInstance`): `DrawList::stroke_arc(center, radius,
      start, sweep, &Stroke, color)` and `UiContext::arc`, with the full
      affine, caps, dashes and clip; a transformed `circle_outline` is a
      closed arc and `stroked_arc` is gone. Tests: `widgets/stroke.rs` arc
      records, `tests/strokes.rs` arc coverage (DPR 1/1.5/2, transformed,
      caps, ring, dashes, direction, clip), gallery cells "Arc (wedges)",
      "Arc (gauge)", "Arc (transformed)".
- [x] **Butt and square stroke ends overcovered when not on the grid.** A
      pixel just inside an end was drawn full. **Done 2026-12-14.** The end's
      edge ramps on both sides (`shade_segment`, `shade_arc`).
- [x] **Shader errors only showed in ignored GPU tests.** **Done
      2026-12-14.** `render/shader_validation.rs` parses and validates every
      shipped `.wgsl` with naga on the CPU, and checks the list is complete.

## Settings window (2026-11-30, `docs/design/settings-window.md`)

- [x] **Settings key capture reads the raw Escape key**, so one Escape both
      cancelled a capture and reached anything else that takes `nav.cancel`.
      **Done 2026-11-30.** `SettingsView` takes a listening binding's frame
      whole: it consumes the input, clears `nav`, and claims Escape, Tab and
      the click from focus; hosts that read input themselves check
      `SettingsOutput::listening` / `SettingsState::listening`. Tests:
      `escape_cancels_a_binding_without_closing`,
      `escape_while_listening_cancels_without_closing_the_window`.

## Overlay, the default theme (2026-11-20)

- [x] **P1 — Selection plate token.** Selected and highlighted rows filled
      with the solid `accent`. **Done 2026-11-20.** `Theme::selection` /
      `Theme::on_selection` (`StyleKey::Selection`, `StyleKey::OnSelection`)
      and `Ink::OnSelectionSecond` (was `Ink::OnAccentSecond`). Forge keeps
      the accent plate; Overlay selects with the accent wash under its
      brightest ink. `List`/`ListView`/`Tree`, the file dialog, dropdown,
      combo box, context menu, menu bar and sheet, the code-completion popup
      and text selection all read them. Test:
      `a_selected_row_is_the_wash_and_its_inks_read_on_it`.
- [x] **P1 — Widgets that hard-code Forge.** **Done 2026-11-20.** New
      tokens: `Theme::knob_top` / `knob_bottom` (`StyleKey::KnobTop`,
      `KnobBottom`) for the switch, slider and scrubber knobs, and the held
      accent `accent_held_top` / `accent_held_bottom` / `accent_held_edge` /
      `on_accent_held` (`StyleKey::AccentHeld*`, `OnAccentHeld`) that an on
      `FilterChip` and a `BadgeTone::Live` badge wear; `StatusBarChrome::hover`.
      Overlay holds the accent wash and ring there, as its design's
      `.fo-chip.is-on`. The toolbar's tool and popup inks, the status zones'
      latch and hover, the status detail rules, the measure line, the view
      gizmo's hover ring, the progress sweep, the info status icon, the drop
      zone, the drag ghost, the thumb plate, and a selected thumb's slot edge
      and the file dialog's page edge now read the theme. `Badge::on_accent`
      is now `Badge::on_selection` (it is for a selected row, whose fill is
      `Theme::selection`). Forge renders as before, but its live badge's
      top moved from oklch 0.40 to 0.42 and a selected thumb's edge is now
      the plain edge.

## Retained-mode performance (comparison and Fable review, 2026-11-11)

- [x] **P1 — reuse prepared text for unchanged blocks (renderer).**
      `prepare_texts` runs for every block (`render/ui_renderer.rs:2036`)
      before the replay decision (`:2057`): about 57% of a replayed 10k frame
      (`append_placements`, `MsdfInstance::new_memo`, `build_fill_unit`, atlas
      and layout-key lookups). When a slot keeps its places, copy last
      frame's prepared instances for blocks the comparison classed `Same`
      (`frame_diff.rs:94-106`), patch colours for `Look` ones; fill-only path
      first (shadow/glow regrouping at `text_prep.rs:265-276` breaks
      per-block ranges). Estimate: renderer 1.55 → 0.7 ms on the grid at 10k;
      immediate callers that keep their labels gain too. Check:
      `glyphs_placed` / `text_instances_built` near 0 on a replayed frame.
      **Done 2026-11-11.** `TextRenderer` keeps a `MsdfPrepared` per place of
      the frame comparison (`select_prepared`), and `prepare_texts` takes the
      comparison's text changes when every record kept its place:
      `MsdfCpu::refresh_texts` leaves `Same` blocks alone and places and
      builds `Look` blocks again into the ranges they had (shadow and glow
      units included, through `block_sweeps`), declining to a full prepare
      when a count differs. Tests: `refreshing_recoloured_blocks_matches_
      preparing_them_from_nothing`, `a_refresh_declines_…`, and
      `glyphs_placed` per frame in the frame oracle. Measured (10k grid,
      comparison on, load average 13 to 19, so rough): immediate `static` /
      `one` / `animated` 2.35 / 2.49 / 2.55 → about 1.6 / 1.7 / 1.8 ms;
      retained `static` 1.57 → 0.68 ms, renderer share of retained `one`
      1.81 → 1.12 ms; `glyphs_placed=0` on replayed frames.
- [x] **P1 — patch changed records in place in ancestors' lists (retained).**
      Today a stale node re-records and every ancestor re-appends all its
      children (`paint.rs:28-49`, `:91-108`; grid `one` copies 20,000 records).
      Keep each placement's ranges per family; when a re-recorded child keeps
      its counts and command shape, overwrite its translated records at each
      ancestor, else fall back. Estimate: grid `one` tree 0.88 ms → µs, deep
      `one` 0.135 ms → µs, `animated` 5 → ~1 ms. Check: `FrameStats::copied`,
      the `draw_from_nothing` oracle.
      **Done 2026-11-11.** `append_translated` returns a `Placed`, and
      `DrawList::patch_translated` overwrites a placed list's records with a
      list of the same `ListShape`; the tree queues changed lists in their
      parents' `dirty_kids` and patches them where they were placed, handing
      the runs patched up (`retained/src/paint.rs`, `Ui::update`). Tests: the
      core patch oracle (400 random rounds, whole and in two spans) and its
      declines, the tree's random oracle with several changes a frame, and
      the counted grid/rows/painter tests (one cell: 1 list recorded, 6
      records patched, 0 placed). Measured against the tree before it (same
      core, alternate runs, load 5 to 8): tree share of grid `one` 0.89 →
      0.001 ms (whole frame with reuse 1.8 → 0.65 ms), `deep-one` 0.145 →
      0.001 ms, `rows-one` 0.065 → 0.027 ms, `animated` unchanged (each cell
      still records its own list).
- [x] **P1 — not every container keeps a list (retained).** 10,001 lists
      hold 30 MB for the grid's 20,000 records (about 2.3 KB per two-record
      list: `DrawList`'s 16 arrays and pre-pushed stacks,
      `draw_list.rs:604-671`); scattered small lists also make recording
      slower (`TextBlock::new` 140 ns a call in the retained run against 12 ns
      immediate). Keep lists at clip/scroll containers or large subtrees only
      (needs the patching above), and drop lists of nodes culled out of view
      (`rows-scrl` grows 110 → 145 lists). Estimate: grid 30 → ~7 MB. Check:
      `TreeStats::lists`, `list_bytes`.
      **Done 2026-11-11** (Bart chose clip/scroll only). Only the root and
      nodes that clip keep a list (`Ui::keeps_list`, fixed for a node's
      life); every other node is drawn into its holder's list, its own drawing
      placed from a scratch list and logged in the holder's `PlacedLog`
      (core, replacing `ListShape`), so a changed node's own records are
      patched there and handed up as before; adding, removing or moving
      children records the holder (`mark_records`). Tests: the log oracle and
      the patch oracle through it, counted grid / clip / rows / painter tests,
      the random oracle (600 rounds once). Measured against the tree before it
      (load about 15): grid lists 10,001 → 1, `list_bytes` 30.1 → 11.8 MB
      (root list 6.9 MB, its log 4.9 MB: the log's size is a follow-up in
      `TODO.md`), tree share of `animated` 5.5 → 1.3 to 1.6 ms, of
      `deep-animated` 1.79 → 1.50 ms, `one` still about 1 µs (1 record
      patched); rows 110 → 2 lists (145 → 2 scrolling), and the out-of-view
      lists are gone with them, but scrolling draws the rows in view again
      (tree share of `rows-scrl` 0.009 → 0.014 ms).
- [x] **P2 — tell the renderer what changed (renderer/tree interface).**
      The renderer spends about 14% of a replayed 10k frame comparing all
      records (`compare_with_last_frame`, `ui_renderer.rs:1452-1500`;
      `frame_diff.rs:205-306`) and keeps a second copy of the frame (~7 MB).
      Let a `DrawList` carry per-record change classes since its last render,
      filled by the tree in O(changed), used instead of the comparison; keep
      the comparison as an oracle behind a feature. Check: `lists_compared=0`,
      `snapshot_bytes=0`.
      **Done 2026-11-11.** A list has a version (a stamp new at each
      `clear`, and its patches since) and, when its owner opts in
      (`DrawList::report_edits`), an edit log: after `begin_edits`, each
      `patch_translated` logs every record it overwrote that changed, as
      `Look` or `Place` by the renderer's own change functions, and the soup
      as the most any vertex or index changed by
      (`widgets/draw_list_edits.rs`). The renderer remembers, per place,
      the id, version, counts and target of the reported list it drew last
      (`FrameSnapshot::reported`): the same version is every record `Same`,
      a log based on that version is its changes, anything else is planned
      from nothing; it keeps no records for such a list. The retained tree
      reports on its root's list and calls `begin_edits` at the start of
      `Ui::frame`. `RenderStats::lists_reported` counts them. The
      `edit-oracle` feature (on in the crate's tests) also compares each
      reported list and panics where a report misses a change. Tests: a
      random oracle of patches, skipped renders and re-records against
      `compare` (`reported_edits_cover_what_a_comparison_finds`), and a GPU
      test of a patched list against fresh renders with its counts; the
      retained bench run with `edit-oracle` on in every scene. Measured
      against the tree before it (load about 22, rough): `lists_compared`
      1 → 0 and `snapshot_bytes` 4.24 MB → 0 on the grid, 1.76 MB → 0 on
      deep; plans replayed and boxes reused as before in every scene; frame
      mean of the grid's `static` 0.75 → 0.47 ms, `animated` 2.45 → 2.07,
      `one` 0.67 → 0.51, with the tree's share of `animated` up about
      0.08 ms (1.29 → 1.37) for classifying what it patches; rows and deep
      within the noise.
- [x] **P2 — keep instance data on the GPU, upload what changed
      (renderer, `frame-reuse.md` Phase 5).** `FrameArena` resets each frame
      (`frame_arena.rs:51`), so `BatchDraws::fill` (`batch_draws.rs:61-114`)
      and `write_buffer` copy and upload everything (about 13.5% of the
      replayed frame). Per-family persistent buffers with the plan's ranges,
      not a buffer per node (10,000 draw calls would cost more than the frame).
      The most work of these.
      **Done 2026-11-11.** Each place of the frame comparison keeps its batch
      arrays, where each record went in them, and a GPU buffer per family
      (`render/place_draws.rs`). A frame drawn from the place's kept plan,
      its text refreshed in place, rewrites only the records classed `Look`
      (analytic and circle records copied, sprites and nine-slices rebuilt
      from their texture entries, text sweeps copied through their unit's
      shift, MSDF icons compared byte for byte, the soup's vertices whole
      when a soup command or the tail changed) and writes them in runs
      joined across gaps under 4 KiB, or the family whole when the runs
      exceed half of it; any other frame fills the place and uploads it
      whole. A place unused for a frame is released at `begin_frame`, all of
      them when the comparison is turned off; lists past the eighth use the
      arenas as before. `RenderStats::records_rewritten`, `place_bytes`.
      Tests: two GPU oracle sequences with their counts (a recolour per
      family, soup and tail, shadowed and glowing text, an icon, all culled,
      a place released and reused, the comparison toggled, nine lists), and
      `set_check_plan` comparing every place with a fill from nothing, byte
      for byte. Measured: bytes uploaded per replayed frame on the grid
      2,976,176 → 176 (`static`), 352 (`one`, one record) and 1,760,176
      (`animated`: the panels, no glyph quads); deep 1,760,176 → 176 /
      352; rows unchanged. Frame means not yet compared with the build
      before it at one load (`frame-reuse.md`, Outstanding).
- [x] **P1 — don't lay out children out of view (retained).**
      `layout_stack` lays out every child (`layout.rs:313-327`): the rows build
      shapes 10,000 labels, 108 ms. A scroll container with main-axis `Fixed`
      children can defer their layout until in view; extent, clamping and hit
      testing must cope. Check: `measured` at build = 54.
      **Done 2026-11-12.** Bart's choices: automatic; laid out within one
      viewport of the view either side, at least half the window; children fixed along the stack and
      fixed, filling or start-hugging across it, in a scroll whose content
      is exact across; a far child that changes waits too. A scroll sizes
      those children without laying them out (`Ui::defer`), lays out the
      ones near its view once it is clamped (`layout_near_view`), and when
      it moves marks itself so the layout reaches it (`mark_below`); a
      child put off is `deferred`, not drawn or hit. `FrameStats::deferred`.
      With the margin chosen the check reads 108 measured in the rows
      build's first frame and 162 in its second (three viewports), not 54;
      the bench now prints the build's counts. Tests: counted rows test,
      and a twin of random scrolls of rows laid out with and without
      deferral, compared frame by frame and hit by hit
      (`docs/design/retained-mode.md`). Build timing waits for a quiet
      machine (load 25 to 28 here).
- [x] **P2 — `append_translated` pushes one paint command per record**
      (`draw_list.rs:996-1006`; `push_paint_cmd` is 12.5% of the retained grid
      profile). Push a run when nothing was culled. Moot after patching.
      **Done 2026-11-12.** The records of an analytic run that are kept are
      stored one after another, so they are pushed as one run (and the soup
      before it committed) once, when any is kept, whatever was culled;
      the paint commands are the same as before. Moot for the scenes'
      frames as the review guessed: since patching, grid and deep frames
      record nothing (`recorded=0`) and never call it, and the bench's A/B
      of grid builds was within noise (pieces of one or two records). What
      it does cost is in a new Criterion bench, `benches/append_translated.rs`
      (16,384 chrome rects placed in pieces of 1, 16 and 256): two
      alternating A/B pairs at load 12, 3.7 and 11.9% faster at 1 record a
      piece, 11.6 and 10.7% at 16, 12.5 and 15.3% at 256 (256: 209 → 180
      µs). Tests: the append oracle; committing the soup when nothing was
      kept fails three of its tests.
- [x] **P2 — `NodeData` is 656 bytes** (`retained/src/ui.rs`; 576 when
      found, grown by patching's fields and the `PlacedLog` every node carries
      though only list holders use it): each `Slot` carries `Option<Memo>`,
      `Option<Signal>` and a version though most props are constants. A side
      table for bound props would about halve it; the log could move behind
      an `Option<Box<…>>` or into a table of holders.
      **Done 2026-11-12: 664 → 384 bytes** (item 7 had grown it to 664).
      A node holds its properties' values only; a bound one's memo, setter
      and version are a `Binding` in `Ui::bindings`, a `SlotMap` (Bart chose
      a slotmap, as citybuilder uses), chained from the node's
      `bindings` key and found by property on notification and on set. The
      `PlacedLog` moved beside the list into the one `Box<Kept>` a holder
      has (Bart's choice). `TreeStats::node_bytes` counts the bindings too.
      Bench, animated grid 10,000: `node_bytes` 21.8 → 13.4 MB (the table's
      capacity is 32,768), the bindings 0.79 MB of it. Tests: the size
      bound `a_node_stays_small` (Bart's choice), `each_bound_property_
      follows_its_own_memo`, and the bindings counted in
      `removing_a_subtree_disposes_of_what_it_owns`; leaving the bindings of
      removed nodes in the table, or finding a node's first binding for any
      property, fails them.
- [x] **P2 — the comparison table shows `static` and `rows-hovr` drawn
      anyway.** A host following `needs_frame` draws 1 of 230 and 35 of 230
      of those frames; add an effective column (mean × needed / frames) to the
      README table. **Done 2026-11-12 (the column; the rerun stays open in
      `TODO.md`).** The retained bench prints an `effective` line per case
      (mean × frames needed / frames run, warm-up included); the README
      table has `effective` and `effective+r` columns, from the table's
      means and the 2026-11-12 counts (1 of 230 for `static`, 35 for
      `rows-hovr`, 230 for the rest), noted as predating the follow-ups
      until the rerun. Immediate mode needs every frame.
- [x] **P1 — text shaped twice (retained or core).** Measured at the offered
      width (`retained/src/layout.rs:276-280`), drawn at its own width
      (`:111-118`); `LayoutKey` includes `max_width` (`shaping.rs:327`). 512
      layouts in 230 `rows-one` frames against 229 immediate. Options: draw at
      the measured-at width (start-aligned only), or drop `max_width` from the
      key when no wrap, no ellipsis, start-aligned, not vertical. Accounts for
      the `rows-one` gap (0.266 vs 0.206 ms). Bart (2026-11-11): neither
      option is good enough; a third is needed before this is taken up.
      Bart (2026-11-12): a prepared text, shaped once and laid out at each
      width, carried from measure to draw. **Done 2026-11-12**
      (`docs/design/prepared-text.md`, Phases 0–5): `PreparedText` keeps a
      text's cosmic-text buffer and lays it out again at each width, a
      `PreparedLayout` carried on the `TextBlock` is used wherever the block
      is looked up (renderer, carets, selection, ink); an ellipsized label
      that fits is shaped once; the retained tree prepares each text node at
      its first measure and keeps it within a 64 MB budget
      (`Ui::set_text_budget`, `TreeStats::text_bytes`). `rows-one`: 391
      shapes in 230 frames, 162 of them the first frame's labels near the
      view, so 229 for the 229 changes, as immediate mode (it was 458).
      At a load average of 20, `rows-one` 0.218–0.225 ms against immediate
      mode's 0.223 (the tree's share 0.014–0.016); the quiet-machine rerun
      stays open in `TODO.md`.
- [x] **P3 — a prepared text whose content changes builds a new buffer
      (core, found 2026-11-12).** `PreparedText::refresh` replaces itself
      with `Self::shape`, a fresh cosmic-text `Buffer` (about 15 heap blocks
      for a label), where `set_buffer` could set the new text into the kept
      one. `panel-chg` (48 labels new every frame): the tree's share is
      0.37–0.56 ms against 0.40–0.47 before prepared text, though it shapes
      the same 48; reusing the buffer, and not extracting the measured
      layout when it is only read for its size, are the candidates. Check:
      the tree's share in `panel-chg`, and allocations per changed label.
      **Done 2026-11-12.** Both. `set_buffer_text` sets a text into a
      kept buffer (cosmic-text reuses each line's text, attributes and
      shaping vectors; `line_starts_into` reuses the line table), and
      `PreparedText::reshape` shapes into it; `measure` reads the size off
      the laid-out buffer (`RunTotals`) and keeps the last two sizes, so a
      text measured at one width and drawn at another makes one layout, and
      the buffer remembers the spec it is laid out under, so drawing at the
      measured width lays nothing out again. `extract` sizes its glyph and
      line vectors up front. A changed label (measured at 420, drawn at its
      own width) went from 43 allocations to 17, against 36 for a new one;
      of the 17, about 15 are cosmic-text's own shaping and layout.
      `a_changed_label_allocates_less_than_a_new_one`
      (`kept_shaping_bytes.rs`, now counting per thread) holds it within two
      thirds of a new label's (a new buffer a change measured 34). Tests:
      `a_text_given_one_content_after_another_lays_out_as_a_fresh_shape_of_each`,
      `a_label_given_new_content_is_shaped_once_and_measured_without_a_layout`.
      Shapes and layouts unchanged (`panel-chg` 11,040 shapes). The tree's
      share in `panel-chg`, at a load average of about 45: 0.31–0.38 ms over
      three rounds (0.37–0.56 before, at about 60), so what remains is
      mostly cosmic-text shaping the 48 labels.
- [x] **P2 — replays stopped by changes that change nothing (core, found
      by Codex 2026-11-11).** `SpriteAtlas::compact` returns `true` with no
      tombstones (`render/atlas.rs:247`) and `Textures::compact` takes that as
      "moved" and bumps the resolution epoch (`render/textures.rs:348`);
      removing an unknown sprite bumps it too (`:593`). Every place then plans
      from nothing. Bump only when something moved.
      **Done 2026-11-12.** `SpriteAtlas::compact` returns a `Compaction`
      (`Unchanged`, `Moved`, `DidNotFit`) and marks the atlas dirty only
      when a sprite moved: compacting again with nothing removed since
      (tombstones stay until an insert recycles them) used to repack, bump
      the epoch and upload the whole atlas each call, as agent-ui's
      thumbnails and project icons call it. `Textures::compact` bumps the
      epoch only on `Moved`, `Textures::remove` only when it unloaded
      something. Tests: `compact_preserves_ids_and_reclaims_shelf_footprint`
      (compacting again is `Unchanged`, nothing dirty) and
      `the_epoch_moves_when_what_a_sprite_resolves_to_may_have_changed`.
- [x] **P2 — test targets do not compile without default features (core,
      found 2026-11-11).** `cargo clippy -p wgpu-gameui --no-default-features
      --all-targets` fails: `tests/frame_oracle.rs` imports `HeadlessGpu`
      (behind `headless`), and `automation/tests.rs:77` calls `run` with a
      fourth argument the featureless `run` does not take. The library itself
      is clean without them.
      **Done 2026-11-12.** `frame_oracle` requires `headless` in
      `Cargo.toml`, as the other GPU tests do; the automation test passes
      `run` its `gpu` argument only under `headless`; `block_glyphs_len`,
      read only by the icon tests, is gated on `phosphor-icons`; the
      `cursor` doctest calls `CursorIcon::image` only under
      `forge-cursors`. `cargo test -p wgpu-gameui --no-default-features`
      passes. The publish workflow's no-default-features step is now clippy
      over all targets, and wgpu-gameui's `CLAUDE.md` lists it. (Listed
      twice in `TODO.md`, under this section and "Rustdoc links".)
- [x] **P2 — a tint or span colour change counts as `Place` (core, found by
      Codex 2026-11-11).** Text recorded under a tint gets
      `style_range_tint` (`widgets/draw_list.rs:3055`, `:3086`), and
      `text_change` classes a change of it, or of a span's colour, as `Place`
      (`render/frame_diff.rs:931`), though it only multiplies colours: a
      container fading rebuilds the plan and uploads everything.
      **Done 2026-11-12.** `text_change` counts a span's colour, a style
      range's colour and `style_range_tint` toward the look, and a span's
      text and underline and a range's extent and underline toward the
      place: refreshing a `Look` block resolves every glyph's colour again
      through the same `append_placements`. Test:
      `span_and_range_colours_and_the_tint_are_looks` (`text_prep_tests.rs`:
      each compares as a look, the refresh equals a fresh prepare, and a
      moved span boundary or range is a place). The range colours were
      beyond the item: an editor recolouring its syntax was a place too.
- [x] **P2 — an empty layer moves later lists to other places (core, found
      by both reviewers 2026-11-11).** A list with no paint stream goes
      through `render_unordered` and takes no comparison place
      (`ui_renderer.rs:2040`), so the lists after it are compared, planned
      and stored in the place of the one before. Correct, but a layer
      emptying rebuilds every later one. Give such a list its place.
      **Done 2026-11-12.** A list drawn without a paint stream takes its
      place (`UiRenderer::hold_place`), leaving what was kept there as a
      frame that drew nothing in it does: the list drawn there next is
      compared with the last one that was, and the lists after it with
      their own. Test (GPU, ignored):
      `a_layer_emptied_and_filled_again_leaves_the_layers_after_it_their_places`
      (`tests/frame_oracle.rs`): the layer over one that empties keeps its
      place every frame, the refilled one replays its plan, and each frame
      draws as a fresh renderer's; without the fix the top layer lost its
      place when the middle one emptied and when it refilled.
- [x] **P2 — a list's `PlacedLog` is about 245 bytes a piece (retained/core,
      found 2026-11-11).** The grid's 20,000 pieces log 4.9 MB beside the
      root's 6.9 MB list (`TreeStats::list_bytes` 11.8 MB, the estimate was
      ~7): each `LoggedPiece` holds a whole `Placed` (offset, clip, two
      `RecordCounts` of ten `u32`s). Most pieces place one or two records, so
      counts relative to the piece before, or a shared clip, would shrink it.
      Check: `list_bytes` on the grid.
      **Done 2026-11-12.** A piece logs its offset, a clip index, where its
      paint runs and numbers start, and two masks of which counts are not
      zero (28 bytes); the counts that are not zero, and the soup, repaint
      and degenerate extras, go as LEB128 varints into one byte pool, and a
      clip into a table deduplicated against the last one pushed. A paint
      run ends where the next piece's starts. `PlacedLog::placed` returns a
      `Placed` by value. Grid at 10,000: `list_bytes` 11,928,384 →
      8,520,560, the log 4.85 → 1.44 MB (about 72 bytes a piece as
      reserved, paint runs included). Test:
      `a_placed_log_reads_back_every_piece_as_placed`
      (`render/append_oracle.rs`): 600 pieces with positions past a byte,
      repeated and alternating clips, culled shadows and repaints read back
      equal to the `Placed` a twin list's `append_translated` returned, and
      fit only lists of their shape; it fails with the varint shift or the
      clip deduplication broken.
- [x] **P2 — lists of clipping nodes out of view are kept (retained, found
      2026-11-11).** A clip or scroll container scrolled out of its holder's
      view keeps its list. Moot for the bench scenes since only clipping nodes
      keep lists (rows: 2 lists), but a long list of nested scroll panes would
      hold one per pane ever drawn.
      **Done 2026-11-12** (Bart chose dropping a list as soon as it is not
      placed, over a byte budget or a grace in frames). After a frame that
      recorded a list, `Ui::drop_unplaced` drops every list the tree as drawn
      no longer places: one whose node's `placed_gen` is not its holder's
      `list_gen`, or whose holder's is not, up to the root. The tree keeps
      the nodes holding lists in `Ui::keepers` (each `Kept` knows its slot),
      so the sweep and `tree_stats` walk those, not every node. A pane
      scrolled back is recorded again. `FrameStats::dropped` counts them.
      Test: `lists_of_panes_scrolled_out_of_view_are_dropped`
      (`crates/retained/src/tests.rs`): 200 rows of a pane holding a pane,
      scrolled through, keep two lists a row in view, each frame drawn as
      from nothing; it fails when only the direct holder is checked (the
      inner panes stay) or a moved keeper's slot is not updated.
- [x] **P3 — the layout cache counts about three quarters of the bytes its
      layouts hold (core, found 2026-11-12).** 10,000 short labels:
      `LayoutStats::bytes` 8.44 MB, heap 11.29 MB (`kept_shaping_bytes`,
      `crates/core/tests/`). `LAYOUT_OVERHEAD` (96 B) and the content's
      length leave out the maps' entries and the vectors' spare capacity, so
      the 16 MiB budget holds about 21 MiB.
      **Done 2026-11-12** (Bart chose a per-entry count with an amortized
      share of the tables over counting the tables by capacity or reporting
      their slack apart). `LAYOUT_OVERHEAD` is a layout's slot (136 B) and
      map entry (33 B), from `size_of`, times 3/2 for the tables' spare
      room; glyphs and lines count by capacity (`ShapedLayout::heap_bytes`)
      and a derived array its `Arc`'s counts. 10,000 labels now count
      10.01 MB of the 10.24 MB the heap holds (the heap was 11.29 before the
      prepared-text change sized the glyph vectors exactly). Test:
      `the_layout_caches_counted_bytes_are_what_it_holds`
      (`tests/kept_shaping_bytes.rs`): 3,000 labels count within a tenth of
      what the allocator handed out (1.02); with 96 B a layout it is 0.86.
- [x] **P3 — the unwrapped layout of right-to-left text sits at x ≈ 8.5e37
      (core, found 2026-11-12).** `natural()` has no width, so
      `shape_cut_layout` lays it out at `f32::MAX / 4` and cosmic-text starts
      a right-to-left line at the width: the glyphs' x lose their precision.
      Only advances and sizes are read from it today (the ellipsis cut,
      measuring), so nothing is drawn wrong; anything that places its glyphs
      would be. `docs/design/prepared-text.md`, deferred bullet.
      **Done 2026-11-12.** It was wider than noted: every block drawn
      without a width was laid out at `f32::MAX / 4`, so a right-to-left
      label, or a centred or right-aligned one, was drawn at about 8.5e37
      (or half that), off any screen. `set_layout` now gives cosmic-text no
      width, which lines each paragraph up at the origin within its own,
      and `align_unwrapped` aligns each line within the block's widest
      (by its alignment, and by its paragraph's direction, the new
      `ShapedLine::rtl`, for `Start` and `End`), also on a layout stacked
      from another's paragraphs, whose widest line an edit can change.
      Tests: `text_without_a_width_is_aligned_within_its_widest_line`
      (`shaping.rs`): right-to-left, left-to-right and mixed texts, one and
      several paragraphs, under every alignment and direction, lay out as
      at the width of their widest line; the paragraph-reuse test runs
      three specs without a width too. Each fails with its half of
      `align_unwrapped` taken out.

---

## Flaky media test (found 2026-10-23)

- [x] **`player::tests::a_device_slow_to_open_starts_from_where_the_clock_has_got_to`**
      (`crates/media/src/player_tests.rs:1019`) failed four runs in a row on 2026-11-12,
      alone and in the workspace (load average 12–16): the sound's segment started at 0, not
      at 100 ms. It passed in the next workspace run, as load fell, so it races something
      (how the late device is handed the clock, or `wait_for_device`); nothing in
      `crates/media` changed since 72e2827. Not yet investigated.
      **Done 2026-11-12.** The test raced the sound thread: it waited for `Fake::open`, which
      turns true inside `Device::open`, and updated the player before the sound thread had
      recorded the device (`control.device`, a few lines later), which `Sound::is_ready`
      reads; not ready, the player rightly did not restart the sound. It failed 283 of 300
      runs alone at load 20. The test now waits for `Sound::is_ready`
      (`Rig::wait_for_ready`), the condition the player goes by: 0 of 300 alone, and no
      failure in 40 runs of the media suite. The player was right; only the test changed.
- [x] **`player::tests::out_of_pictures_the_clock_waits_for_them`** (`crates/media/src/player_tests.rs`)
      failed now and then under load (recorded three times: 2026-10-21, -23 and -29), a later
      picture shown a second on than the second one.
      **Done 2026-11-12.** The worker does not rest at `Ahead::frames` while it has less than
      the 300 ms sound floor (`SOUND_FLOOR`, `worker.rs`) known ahead: in `h264_aac.mp4` it
      rests with eight pictures queued, not two. The test waited for two and read the queue
      before the worker got further, so a slow test saw up to picture 8 (a 500 ms sleep there
      made it fail every time). It now plays `baseline_full_range.mp4`, which has no sound, so
      the worker rests at exactly two until the player takes one: 0 of 200 runs failed at load
      11, and it passed with the 500 ms sleep in. Only the test changed.

## Rustdoc links (found 2026-11-10)

- [x] **P2 — `RUSTDOCFLAGS="-D warnings" cargo doc -p wgpu-gameui --no-deps`
      fails on 48 broken or private intra-doc links** (50 by 2026-11-12, plus 3 in
      `wgpu-gameui-code`, 1 in `-media` and 1 in `-retained`). Also recorded as
      "P3 — `cargo doc` has 28 warnings again".
      **Done 2026-11-12.** Links to items not in scope got full crate paths, and
      links to private items say what the item does. The 30 "See the [module
      docs](self)" links sat on types in private modules, whose docs users never
      see: Bart chose to move each module's `//!` docs onto its main type (the
      module keeps its first paragraph) and point the secondary types at it, across
      23 modules. That exposed a link the private module had hidden
      (`super::Tree`, now `TreeNode`). `RUSTDOCFLAGS="-D warnings" cargo doc
      --workspace --no-deps` is clean and is now in the gate (CLAUDE.md's build list
      and `publish.yml`). Follow-ups in TODO.md: other private modules' docs, and
      the links that break without default features.

## Flaky allocation test (found 2026-11-11)

- [x] **`render::draw_plan::tests::lists::planning_a_warmed_frame_allocates_nothing`**
      (`crates/core/src/render/draw_plan_tests.rs`) failed once in five
      `cargo test --workspace` runs (`allocations` not 0).
      **Done 2026-11-12.** The suspected cause was confirmed: `prepare_icons` snapshots the
      process-wide icon-font registry into a `Vec` that starts at capacity 4, and the lib run
      registers five fonts (Phosphor and four from tests in `icon_font.rs` and `text.rs`), so a
      fifth arriving between the warm-up and the measured frame regrows it on the measuring
      thread (registering four fonts there gave `allocations` 1). Bart chose to keep
      production as it is: a frame after a registration isn't warmed. The test reads the
      registry's count (`icon_font_count`, test-only) before its last warm-up and after
      measuring, and warms and measures again if it changed (checked by registering fonts in
      the first round: it measured 1, then 0).

---

## Cross-notifier follow-up audit (2026-08-19)

These items came from regressions found while migrating cross-notifier to gameui.

### P0 — Start here

- [x] **P0 — Make paint and input z-order first-class and shared.** A `DrawList`
      is rendered in primitive pass order (nine-slices → colour → icons → MSDF
      icons → text), not arbitrary painter's order. `LayerStack` correctly orders
      whole lists, but widgets within one list cannot express cross-primitive
      overlap safely. Introduce an explicit ordered command/node model with a
      stable layer ID, z-index/pass group, and insertion sequence. Render it
      back-to-front and dispatch input through the same ordering topmost-first.
      Give popups/tooltips/menus explicit priorities rather than relying only on
      layer push order. Add regressions for overlapping quad/text/icon widgets,
      multiple popups, and input targeting the visually topmost widget.

- [x] **P0 — Unify painted geometry and hit geometry.** Widgets currently paint
      a `Rect` and independently perform `rect.contains`, while more complex
      widgets separately derive popup, row, and child hit regions. Emit a stable
      `InteractionNode`/`HitRegion` alongside paint commands, carrying widget ID,
      final bounds or shape, inherited clip/transform, z/layer, enabled/capture
      policy, and cursor. Centralize topmost-first hit traversal and return a
      common `Response { rect, hovered, pressed, clicked, focused, ... }` from
      interactive widgets. The exact arranged geometry must drive both painting
      and interaction. Test clipped, transformed, scrolled, animated, and
      overlapping controls, and expose the candidate/winner chain in diagnostics.

- [x] **P0 — Integrate interactive `UiContext` widgets with the existing layout
      system.** Added binding-neutral `StackChild` declarations for existing
      `HStack`/`VStack` fixed/fit/fill/percent sizing, constraints, weights,
      cross-axis alignment, and stable `NodeId`; `LayoutResult::child_items()`
      exposes identity with geometry. `UiContext::rect_begin`/`rect_end` and
      `draw_in_rect` draw each child exactly once in its resolved local rect with
      no callback replay. Cross-notifier's server settings row is the first real
      migration fixture and no longer maintains manual x coordinates or guessed
      button padding. Baseline measurement remains part of contextual measurement
      work below rather than this replay-free P0.

### P1 — Complete the pipeline

- [x] **P1 — Return repaint requirements and deadlines from a UI frame.** Build
      on the existing animation clock with a host-facing
      `UiFrameResult { changed, needs_repaint, next_deadline }` that aggregates
      widget transitions, toast/tooltip timing, caret blinking, and externally
      registered animation. Clamp invalid or very large delta times. Event-driven
      hosts must be able to schedule another frame without relying on incidental
      mouse movement.
      *(Landed 2026-09-17: `UiState::end_frame` returns
      `UiFrameResult { needs_repaint, next_deadline }`; `Frame::run`/`run_layers`
      return `(R, UiFrameResult)`. `begin_frame` ticks anim+toasts+tooltips with
      one sanitized `dt` (clamped to `MAX_DT` = 100 ms, invalid → 0);
      `request_repaint_after` covers app-owned timers. See the 2026-09-17
      section below.)*

---

## Architecture / Core Plumbing

- [x] **P0 — Public `UiRenderer`/`Backend`** that owns the wgpu pipeline, sampler,
      atlas, and consumes a `DrawList` per frame. (`src/render/ui_renderer.rs`)
- [x] **P0 — Texture atlas / sprite registry.** Dynamic shelf packer with grow
      (`src/render/atlas.rs`), `load_sprite_rgba8` + `register_nine_slice` on
      `UiRenderer`. `IconDraw`/`NineSliceDraw` now carry pre-resolved
      `SpriteId`/`NineSliceId` with name fallback.
- [x] **P0 — Matrix / transform stack** (`UiPush`/`UiPop`/`UiTranslate`/`UiAlign`/
      `UiCenter`/`UiRotate`/`UiScale`). 2x3 affine stack lives on `DrawList`
      so existing widgets that take absolute `Rect`s pick it up transparently;
      `UiContext` (`src/ui_context.rs`) is the Teardown-verb façade.
- [x] **P0 — Color / tint stack** (`UiColor`/`UiColorFilter`) with sub-tree alpha
      multiplier. Lives alongside the transform stack on `DrawList`; primitive
      methods multiply input color by current tint at push time.
- [x] **P0 — Clip / scissor stack.** `push_clip(rect)`/`pop_clip()` with draw
      commands grouped per clip stack. `Table::draw_cell` text is currently
      *not actually clipped* by `content_rect`.
- [x] **P1 — Unify widget API around `DrawContext` + `Rect`.** `Dropdown::draw`
      and `Button::draw`/`draw_at`/`draw_nine_slice` now take `&mut DrawContext`
      instead of individual `(&mut DrawList, &Theme, &InputState)` params.
      `DrawContext::register_focus(id)` auto-scopes to the active layer.
      Checkbox, Slider, and TextInput now take `&mut DrawContext` too. Remaining
      non-interactive widgets (Tabs, ProgressBar, ScrollView, Table, Tooltip,
      ImageButton) still take individual params — deferred to follow-up passes.
- [x] **P1 — Replace `String` keys in draw commands with interned `IconId`/
      `SpriteId`/`u32` handles** produced by the atlas. (Both still accept
      string-keyed helpers for ergonomics; `icon_sprite`/`nine_slice_id` are the
      allocation-free path.)
- [x] **P1 — Don't `unwrap()` glyphon errors in `TextRenderer::prepare`/
      `render`** (`src/text.rs:103,130`). ~~Bubble as a typed `UiError`.~~
      Obsoleted by the MSDF rewrite (Phase 1-3): glyphon's fallible GPU
      `prepare`/`render` stage was replaced by the custom `MsdfGlyphAtlas` path.
      There is no `fn prepare` anymore and `render` is infallible — a crate-wide
      grep finds zero uses of glyphon's GPU error API. The only remaining
      `expect`s in `text.rs` are `FontSystem` lock-poison guards (another thread
      panicked holding the lock = unrecoverable; propagating the panic is the
      correct idiom, not a recoverable `UiError`).
- [x] **P1 — Cache glyphon `Buffer`s by content+size hash or pool them.**
      Done better than pooling buffers: shaped glyph layouts (relative glyph
      positions plus the laid-out size) are cached on the shared font system
      (`SharedFontSystem`, `src/shaping.rs`), keyed by every attribute that
      changes the layout (`LayoutSpec`) and the content. `TextMeasurer` and
      `TextRenderer` share them, so a block measured for layout is drawn
      without shaping it again. Least-recently-used eviction past a 16 MiB
      budget; `SharedFontSystem::db_mut()` and `clear_caches()` drop them when
      fonts change; `layout_stats()` reports hits and shapes.

---

## Draw Primitives

- [x] **P0 — Rounded rectangles.** `theme.border_radius` exists but is never
      used. Teardown's `UiRoundedRect` is widely used. Tessellate or SDF.
- [x] **P0 — Lines / strokes** (`line(p0, p1, thickness, color)`) with
      thickness/joins/caps/AA. Teardown's `DrawLine` is top-30. Also needed
      for slider tick marks, debug overlays.
- [x] **P1 — Circles / arcs / ellipses** (`DrawList::circle`, `circle_outline`, `stroked_arc`; `UiContext::circle`, `circle_outline`).
- [x] **P1 — Textured quad with explicit UV rect.** Atlas `AtlasRegion::uv()`
      drives icon UVs, with optional tint per draw.
- [x] **P1 — Nine-slice border metadata.** `register_nine_slice(name, sprite,
      border)` on `UiRenderer` records source rect (via SpriteId) + per-side
      borders, with tint per draw.
- [x] **P1 — Vector icon library (Phosphor, MSDF).** Curated `PhosphorIcon`
      enum (regular/line weight, MIT TTF vendored under `assets/fonts/phosphor/`)
      rendered through a dedicated MSDF icon atlas that reuses the text MSDF
      generator/pipeline (extracted `MsdfTextureGpu` GPU mirror; icon atlas keyed
      `PHOSPHOR_FONT_ID`, `ref_px = 64`). API: `DrawList::icon_msdf(rect, icon,
      tint)` (fit-centred into the rect via `fit_centered`, transform/tint/clip
      aware, rotation-capable) and the stateless `Icon::new(PhosphorIcon).tint(..)
      .draw(rect, list)` widget. Adopted by the `NumberInput` `+`/`−` steppers.
      Behind the default-on `phosphor-icons` feature; widgets fall back to text
      glyphs when it's off.
- [x] **P2 — Gradient helpers** (linear/radial). `DrawList` constructors over
      the per-vertex color path: `linear_gradient(rect, start, end, angle)`
      (exact at any angle — a linear ramp is affine, so the four corner colors
      are projected onto the gradient axis and bilinear interpolation reproduces
      it), plus cheaper `horizontal_gradient(rect, left, right)` /
      `vertical_gradient(rect, top, bottom)`. `radial_gradient(rect, inner,
      outer, segments)` draws a triangle fan (≥3 wedges) whose radius reaches the
      farthest corner and is clipped to the rect, so the whole rect fills;
      transform/tint/clip-aware like the other soup primitives.
- [x] **P2 — Text outline / shadow** (`UiTextOutline`, `UiTextShadow`). Already
      shipped via the MSDF text path: `TextBlock::with_outline(r,g,b,a,width_px)`,
      `with_shadow(r,g,b,a,dx,dy,softness)`, and a bonus `with_glow(r,g,b,a,
      radius_px)`; backed by `TextOutline`/`TextShadow`/`TextGlow` (all exported).
      Rendered by the back-to-front glyph sweep in `src/text.rs` (not feature-
      gated); gallery has Outline/Shadow/Glow demo rows.
- [x] **P1 — GPU-native component chrome and analytic box shadows.** Fixed-size
      `Background`/`QuadStyle`/`EdgeStyle` values and `SurfacePainter` compose
      gradients, unequal rounded borders, structural lines, CSS-ordered shadows,
      and explicit padding-box insets. `BoxShadow` + `CornerRadii` support crisp
      or blurred outset/inset rendering, spread, asymmetric corners, clipping,
      and nonsingular full-affine transforms through one retained GPU instance
      per shadow. Chrome and shadows share one ordered tagged instance stream, so
      arbitrary alternation preserves source-over order in one direct upload and
      one instanced draw. Renderer-owned arenas and warm `DrawList::clear()`
      rebuilds allocate nothing, and `RenderStats` exposes runs/draws/uploads/
      reallocations. Chromium
      153 fixtures cover 24 cases at DPR 1/1.5/2, deterministic GPU tests cover
      geometry/ordering/transforms, and migrated component rows are present in
      the widget and menu galleries. API: `BoxShadow`, `CornerRadii`,
      `ShadowInstance`, `Background`, `GradientAxis`, `EdgeWidths`, `EdgeStyle`,
      `QuadStyle`, `StructuralLine`, `SurfacePainter`, `ChromeTheme`, and
      `RenderStats`.

---

## Widgets

- [x] **P0 — Dropdown / combo / select.** `Dropdown<'a>` + caller-owned
      single-owner `DropdownState`/`DropdownId` (one open at a time, like
      `FocusState`). Button drawn inline; the open list floats in a `Popup`
      layer pushed at frame-top (blocks clicks underneath). Click/Esc/
      click-outside close, hover highlight, selected highlight, scroll-clipped
      past `max_visible`. `src/widgets/dropdown.rs`. Keyboard nav + Tab-focus
      deferred (P1 below).
- [x] **P1 — Dropdown keyboard nav.** Arrow Up/Down + Enter to select, and
      register the dropdown in `FocusState` so Tab reaches it (open with
      Space/Enter). Same-frame open on keyboard activation (geom set immediately
      so the list appears without a one-frame delay). `Dropdown::draw` takes
      `&mut DrawContext` (which bundles `DrawList` + `FocusState` + `Theme` +
      `InputState` + screen dimensions). `key_up`/`key_down`/`key_space` added
      to `InputState`.
- [x] **P0 — ScrollView / scroll container** (general — `ScrollView` widget
      with caller-owned `ScrollState`, vertical+horizontal scroll, wheel
      input, draggable thumb, lives in `src/widgets/scroll_view.rs`. `Table`
      now uses it).
- [x] **P0 — Modal / dialog / popup layer** with z-order stacking and input
      gobbling. `LayerStack` in `src/layer.rs` plus
      `UiContext::modal_begin`/`modal_end`/`popup_begin`/`popup_end`.
      `InputState::mouse_consumed` tracks layer-dispatch capture.
- [x] **P0 — Popup / portal layer** for dropdowns, context menus, tooltips.
      `LayerStack::push_popup`/`push_tooltip`. Tooltip refactored to render
      onto its own layer via `TooltipLayer::draw_into_layers`.
- [x] **P0 — Image / sprite widget** with sizing/aspect/tinting/UV-rect.
      `Image` (`src/widgets/image.rs`) draws a `SpriteId` or string key into a
      dest box with `ImageFit` (Stretch/Contain/Cover/ScaleDown/None),
      `ImageAlign`, tint, and automatic UV cropping for `Cover` (via
      `DrawList::image_cropped`). Natural size supplied by the caller (from
      `UiRenderer::image_size`); aspect fits fall back to Stretch without it.
- [x] **P1 — Image / icon button.** `ImageButton`
      (`src/widgets/image_button.rs`) layers the `Image` widget (full
      `ImageFit`/`ImageAlign`/tint) over `Button`-style chrome with
      hover/press/disabled feedback, returning a click bool like `Button`.
      `.bare()` drops the chrome (image is the hit target, overlay-only
      feedback); `.padding()` insets the image. Disabled dims via overlay so
      string-key sources without tint still read as disabled.
      *Replaced by `Pressable` (2026-09-26):* `ImageButton` and the
      `image_button_key` / `image_button_sprite` verbs are gone. An image
      button is now an `Image` drawn in a `Pressable`'s content closure
      (`Pressable::new().draw(rect, ctx, |key, ctx| ...)`, or the
      `UiContext::pressable(key, w, h, content)` verb). `Pressable` is Forge's
      `Key`: it owns hover/press/click, focus and Space/Enter, the material
      (tone, hollow, held, travel, radius, `.bare()`), and fades its content
      by the material's disabled alpha through the tint stack. `Button` and
      `IconKey` are built on it. Button labels now centre on the face (1px
      higher than before) and a disabled label fades like the rest of the
      key instead of switching to `TextDim`.
- [x] **P1 — Radio button group.** `RadioGroup<'a>`
      (`src/widgets/radio.rs`) draws a mutually-exclusive option set from vector
      primitives (dot = `input_background` fill + `input_border` ring; selected
      adds an `accent` inner dot — no atlas assets needed). Caller owns the
      selected index: `draw(selected, rect, ctx) -> Option<usize>` returns the
      new index on change (click or, while focused, arrow keys). Builders:
      `new(&[&str])`, `.focusable(FocusId)` (one Tab stop for the whole group +
      arrow nav: Up/Down vertical, Left/Right horizontal, clamped no-wrap),
      `.horizontal()` (cells sized to measured label width), `.spacing(px)`.
      Façade verb `UiContext::radio_group(options, selected) -> usize`
      auto-places/advances like `checkbox`. `measure(list, style) -> (w, h)`
      reports the extent the options need (dot diameter × gap × shaped label
      widths, per orientation) — a caller cannot derive it, and layout
      inspection caught the gallery's hand-guessed height cutting off a row.
- [x] **P1 — Tree view / collapsing header.** `TreeNode`
      (`src/widgets/tree.rs`) draws one row — a disclosure triangle + indented
      label for *branches*, a terminal *leaf* otherwise — against a `Rect`/
      `DrawContext`. **Action-icon slots** (`with_leading`/`with_trailing` taking
      `&[TreeAction]`, sprite or string-key via `TreeIcon`) give the
      scene/layer-outliner shape: a leading visibility toggle + right-aligned
      rename/delete, each its own hit target — clicking one returns its
      `TreeAction::id` via `TreeNodeOutput::action` and does *not* select/expand.
      Interaction: the disclosure triangle toggles; the label/body selects (and
      *also* toggles only with `with_toggle_on_label`); actions fire alone.
      Caller-owned `TreeState` holds the expanded set + single-owner selection
      (`select`/`is_selected`/`toggle`/`set_expanded`/`collapse_all`);
      `with_default_open` expands a node the first time its `TreeId` is seen.
      Highlight spans the full row width; honors `mouse_consumed`. Façade
      `UiContext::tree_row(id, TreeNode)` → `TreeNodeOutput` is the rich verb;
      `tree_node`/`tree_node_open` (whole-row toggle) + `tree_leaf` are the
      no-icon convenience path, all with automatic per-depth indentation +
      auto-advance and `tree_pop`, backed by `UiState::tree`. Keyboard arrow-nav
      landed with the keyboard-navigation P1 (see below): `TreeState` nav-ring +
      `begin_frame`/`register_nav`/`end_frame(focused)`.
- [x] **P1 — Number input / spin box** with validation. `NumberInput`
      (`src/widgets/number_input.rs`) wraps a `TextInput` (inheriting cursor /
      selection / clipboard) around an `f64` value: parses + clamps to
      `[min, max]`, with +/- step buttons, mouse-wheel stepping, and Up/Down
      arrow stepping (both gated on focus so they never hijack page scroll or
      collide with text editing — single-line `TextInput` ignores Up/Down).
      `decimals` sets precision (`0` = integer). Text is sanitised to numeric
      characters while editing; the value owns the text when unfocused (external
      changes win), and `Enter` canonicalises. Façade
      `UiContext::number_input(id, &mut f64, min, max, step, decimals, w)`.
- [x] **P1 — Drag handle / window-mover.** `DragHandle`
      (`src/widgets/drag_handle.rs`) is a draggable grab-zone drawn against a
      `Rect`/`DrawContext`. It claims a caller-owned `DragCapture` (keyed by a
      stable `DragId`) on press so it can't fight sliders/scroll-thumbs/adjacent
      handles, and reports the per-frame pointer movement as
      `DragHandleOutput { dragging, started, released, delta }`. The delta is
      *consumed from* `InputState::drag_delta` — i.e. it composes with a
      caller-owned `DragTracker` (the "uses both" pattern the drag modules
      describe): run `DragTracker::update` each frame, then thread one shared
      `DragCapture` into every handle. `DragHandle::new()` draws title-bar chrome
      (panel background + hover/drag highlight + a centred grip glyph or a
      left-aligned `with_label`); `bare()` is a chrome-less pure hit-zone.
      `drag_rect(id, cap, handle_rect, &mut target, ctx)` is the convenience that
      applies the delta straight to a target `Rect`. Honors `mouse_consumed`.
      (No `UiContext` flow verb: a free-moving window is absolute-positioned, so
      it doesn't fit the auto-advance layout flow — use the widget directly with
      `UiState::drag` as the shared capture.)
- [x] **P1 — Movable in-app window.** `Window` (`src/widgets/window.rs`) is an
      interactive titled window: dragging the title strip moves it (via
      `DragHandle::bare` on the shared `DragCapture`), a close key sized to fit
      the strip reports `WindowOutput::close_clicked`, and `.resizable(true)`
      adds a bottom-right grip (drag id `id + 1`, `CursorIcon::ResizeDiagonal`)
      clamped to `.min_size([w, h])`. `.bounds(rect)` keeps the whole window
      inside (bounds win over the minimum). Placement is caller-owned
      `WindowState { rect }`; `WindowOutput::interaction_ended` fires once per
      move/resize release so hosts persist without per-frame writes. Returns the
      body rect (below the strip, above the resize band) for content. The host
      picks the layer: `push_modal` to block, `push_popup` to float. Themed by
      the new `ChromeTheme::window: WindowChrome` family (`StyleOverlay::set_window`,
      `StyleResolver::window`) and `StyleKey::WindowTitleHeight` (24). The default
      `WindowChrome` is a **stand-in** (popover surface/shadow + dock header)
      until the window design handoff lands — swap theme values only.
- [x] **P1 — List / grid / virtualized list.** `List` (`src/widgets/list.rs`)
      is a general virtualized iterator over a flat `count` of items: it sets
      `ScrollState::content_size` and drives `ScrollView` (vertical), culling to
      the visible index range so a 10k-item collection costs a screenful. `List`
      owns no data — the caller passes `count` and a content closure
      `FnMut(&mut DrawList, Rect, ListItem)`; the widget draws the row chrome
      (selection/hover/zebra) and handles interaction, the closure fills the
      cell. Single column is a list; `.columns(n)` packs an `n`-wide grid
      (left-to-right, top-to-bottom) with `.with_gap(col, row)`. Selection is
      caller-owned in `ListState` (scroll + selected set + keyboard cursor):
      `SelectionMode::{None, Single, Multi}` — plain click replaces, Ctrl-click
      toggles, Shift-click selects the inclusive range from the anchor. With
      `.focused(true)`, arrow keys move the cursor (Up/Down by a column, Left/
      Right within a grid row), Home/End jump, Enter/Space activate, and the
      cursor auto-scrolls into view; edges are debounced like `Tree`. Returns
      `ListOutput { clicked, activated, hovered, mouse_over_content }`. Honors
      `mouse_consumed`. Like `Table`/`ScrollView` it takes a raw `&mut
      InputState` (it consumes the wheel), not a `DrawContext`. No `UiContext`
      façade yet (raw widget first, as Tree shipped).
- [x] **P2 — Color picker.** `ColorPicker` (`src/widgets/color_picker.rs`) +
      `ColorPickerOutput`. SV square (white→hue→black, one per-corner gradient) +
      vertical hue spectrum bar + opt-in alpha bar (`.with_alpha(true)`, with a
      checkerboard under an opaque→transparent fade). Caller owns the color as
      `Hsva` (HSV is the source of truth so dragging S/V to an edge never loses
      hue); `draw(hsva, id, capture, rect, ctx) -> ColorPickerOutput { hsva,
      rgba, changed, dragging }`, threading like `Slider`'s value. Drag ownership
      via a shared `DragCapture` from a single `DragId` — each of the three
      sub-regions derives a collision-resistant id (private `region_id` mix), so
      SV/hue/alpha never co-claim one drag and don't clash with sibling drag ids.
      Builder: `.with_alpha`/`.with_bar_width`/`.with_gap`. Supporting additions:
      new `wgpu_gameui::color` module (`Hsva` + `hsv_to_rgb`/`rgb_to_hsv`) and
      `DrawList::quad_gradient(rect, [TL,TR,BR,BL])` per-corner gradient soup.
- [x] **P2 — Separator / divider.** `Separator` (`src/widgets/separator.rs`)
      + `Orientation { Horizontal, Vertical }`. Stateless, non-interactive: draws
      through a `&StyleResolver` like `Panel` (no `DrawContext`). Builder:
      `Separator::horizontal()`/`vertical()` then `.with_thickness(px)` /
      `.with_color([f32;4])` / `.with_inset(px)`; `.draw(rect, list, style)`. The
      rule is centered on its cross axis within the given `Rect` (hand it a taller
      cell and it sits mid-line), inset trims both ends, and length ≤ 0 draws
      nothing. Defaults are theme-relative: thickness = `StyleKey::BorderWidth`
      (min 1px), color = `StyleKey::PanelBorder`.
- [x] **P2 — Toast / notification / banner.** `Banner<'a>` is a stateless,
      non-interactive severity strip (`Severity::{Info,Success,Warning,Error}`):
      tinted background + left accent bar + optional bold title + wrapped
      message. Ctors `new/info/success/warning/error`, `.with_title(..)`,
      `measure_height(list, style, width)` for auto-sizing, `draw(rect, list,
      style)`. Accent colors are fixed RGBA (theme has no success/warning yet).
      `ToastStack` is the caller-owned transient layer (mirrors `TooltipLayer`'s
      `push`/`tick(dt)`/`draw` lifecycle): `push(Toast)`, `tick(dt)` ages and
      drops past-`ttl` toasts, `draw(screen_w, screen_h, list, style)` renders
      newest-nearest-corner banners with a last-`fade`-seconds alpha ramp via the
      draw list's tint stack (no animation state needed). Builders
      `with_corner(Corner::{Top,Bottom}{Left,Right})/with_width/with_max/
      with_fade/with_gap/with_margin`; `Toast::new(..).with_title(..).with_ttl(..)`
      (`DEFAULT_TTL` = 4s).
- [x] **P2 — Group / titled panel** (workshop equivalent of `UiWindow`).
      `Group<'a>` is a stateless titled container drawing through a
      `StyleResolver`: reuses `Panel::draw_at` for the bg+border, adds a
      lightened header strip (`header_h = FontSize + 2*pad`) with a `PanelBorder`
      separator and a `TextHighlight`-colored, vertically-centered title.
      `Group::new(title).with_padding(px)`; `draw(rect, list, style) -> Rect`
      **returns the inner content rect** (below the header, inset by padding,
      clamped ≥0) so callers lay children inside; `content_rect(rect, style)`
      computes it without drawing.
- [x] **P1 — Tooltip hover delay actually works.** `TooltipLayer::tick(dt,
      input)` accumulates hover time per region; `is_visible()` only
      returns true once the configured `with_delay_ms` has elapsed.
- [x] **P1 — Slider drag capture identity.** `DragCapture`/`DragId`
      (`src/widgets/drag.rs`) arbitrate a single drag owner across the UI.
      `Slider::draw` now takes `id: DragId` + `&mut DragCapture` instead of a
      caller `bool`, claims the drag only when the capture is free, and updates
      its value only while it owns the capture (also honors `mouse_consumed`).
- [x] **P1 — Checkbox fallback rendering** when icon textures aren't loaded.
      `Checkbox` now defaults to a theme-driven vector box + contrast checkmark
      (no atlas assets, never blank). Opt into textures via
      `Checkbox::with_icons(SpriteId, SpriteId)` (pre-resolved, guaranteed
      non-blank) or `with_icon_keys(&str, &str)` for knowingly-preloaded keys.

---

## Layout

- [x] **P1 — Min/max size constraints.** `Constraint { min, max }`
      (`Constraint::min`/`max`/`between`, CSS semantics: min overrides max)
      clamps a resolved dimension orthogonally to `SizeSpec`. `Size` gained
      `min_width`/`max_width`/`min_height`/`max_height`; `VStack`/`HStack` gained
      `.constrain(Constraint)` applied to the last-added child. (Single-pass for
      `Fill` — a clamped fill child doesn't redistribute slack.)
- [x] **P1 — Per-child alignment within stack cells** (Center/Start/End on
      cross axis). `CrossAlign` enum (Start/Center/End/Stretch), `align()`
      builder on VStack and HStack. VStack respects alignment on the width
      axis, HStack on the height axis. `src/layout.rs`.
- [x] **P1 — Content-driven children.** The concrete gap (`content_size` always
      0.0 for `Fill`/`Percent`) is addressed by per-child alignment: `Fill` and
      `Percent` children now have proper `cross_size` control via alignment, and
      `Stretch` fills the cross-axis span as before. Full generic-child content
      driving (passing `impl LayoutNode` into stacks instead of raw pixel sizes)
      deferred to P2 as a larger API refactor. `src/layout.rs`.
- [x] **P1 — Z-order / layers** (required for popups/modals). `LayerStack`
      provides ordered Modal/Popup/Tooltip layers; `UiRenderer::render_layers`
      renders base → layers in order.
- [x] **P2 — Weighted children** beyond equal-share `Fill`. `StackChild` gained a
      `pub weight: f32` (default 1.0) and both stacks a `.weight(f32)` last-child
      builder: `VStack::new(8.0).child_fill(0.0).weight(2.0).child_fill(0.0).weight(1.0)`
      splits remaining space 2:1. Each `Fill` child gets
      `remaining * (weight / sum_of_fill_weights)`; default weight 1.0 reduces to
      the old `remaining / fill_count` byte-identically (back-compat). Ignored for
      non-`Fill` specs.
- [x] **P2 — Wrap / flow layout** (inventory grids, mod lists). New
      `layout::Flow` node: `Flow::new(spacing).with_run_spacing(r).with_padding(p)
      .item(w, h)…` lays items left-to-right, wrapping to a new row on width
      overflow. Implements `LayoutNode` (`rects[0]` = bounds, `rects[1..]` = items
      top-aligned in add order). `content_size()` gives unwrapped single-row
      extents; `measure_height(width)` returns the true wrapped height for sizing a
      `Fit`/scroll container around it.
- [x] **P2 — Main-axis justification (`justify-content`).** `MainAlign`
      (`Start`/`Center`/`End`/`SpaceBetween`/`SpaceAround`/`SpaceEvenly`) on both
      stacks via `HStack::new(8.0).justify(MainAlign::SpaceBetween)…`. Distributes
      leftover main-axis space; defaults to `Start` (byte-identical) and is a no-op
      when a `Fill` child already consumed the slack (mirrors `flex-grow` vs
      `justify-content`). Completes the flexbox model alongside weighted `Fill`
      (`flex-grow`), `CrossAlign` (`align-items`), and `Flow` (`flex-wrap`); the
      remaining CSS-flex gap is `flex-shrink`.
- [x] **P2 — Stable node IDs in `LayoutResult`.** New `NodeId(pub u64)` (with
      `From<u64>`); tag children via `.id(n)` on `VStack`/`HStack` or
      `Flow::item_id(n, w, h)`, then resolve order-independently with
      `LayoutResult::get_by_id(n) -> Option<Rect>`. `LayoutResult` is now
      encapsulated (private `entries`) behind accessors —
      `container()`/`get(i)`/`get_by_id(id)`/`children()`/`iter()`/`len()`/
      `child_count()` — so positional `[i]` indexing (fragile under reordering) is
      retired. Builders funnel through a private `StackChild::new`.
- [x] **P2 — Borrow/arena API for `LayoutResult`.** `LayoutNode::layout_into(
      bounds, &mut LayoutResult)` is now the trait primitive (clears + refills a
      caller-owned buffer, reusing its capacity → zero per-frame allocation);
      `layout()` is a provided convenience wrapper that allocates. `Positioned`
      gains `layout_screen_into(w, h, &mut buf)`. Frame-loop callers hold one
      `LayoutResult` as scratch — mirrors the `ScrollState`/`DragCapture`
      caller-owned convention. Bench `layout_resolve` now has `alloc` vs `reuse`
      arms.

---

## Input & Focus

- [x] **P0 — Real focus model.** Caller-owned `FocusState`/`FocusId`
      (mirrors `DragCapture`/`DragId`) is the single focus owner: at most one
      widget focused at a time. `TextInput.draw(id, &mut focus, …)` registers
      itself in the draw-order Tab ring and requests focus on click; Tab /
      Shift-Tab cycle, Esc and click-elsewhere blur, only the focused input
      consumes keys. `TextInput.focused: bool` removed. Modal-scoped Tab
      trapping deferred (see below).
- [x] **P1 — Modal/popup-scoped Tab trapping.** Tab cycling is scoped to the
      active layer via `FocusState::register_layer(id, layer_idx)` and
      `end_frame(Some(layer_idx))`. Base layer focusables are excluded from
      Tab order when a modal/popup is active. Click-to-focus already respects
      `mouse_consumed`. `DrawContext.register_focus(id)` auto-scopes based on
      `DrawContext.active_layer`. (`src/widgets/focus.rs`,
      `src/widgets/mod.rs`)
- [x] **P0 — Full key event model.** `InputState` now has `key_left`,
      `key_right`, `key_home`, `key_end`, `key_delete`, `shift_pressed`,
      `ctrl_pressed`. Arrows/Home/End/Delete on physical keys; Shift/Ctrl as
      held modifiers. Ctrl+A/X/C/V handled via ASCII control codes in
      `text_input` or `ctrl_pressed` + letter. Blocks usable text editing.
- [x] **P0 — Hit-testing respects clip stack and z-order.** Layer-aware
      input dispatch via `InputState::mouse_consumed` +
      `LayerStack::input_for_layer`/`input_for_base`. `is_hovered()` honors
      the flag automatically. (Note: existing widgets that call
      `rect.contains(input.mouse_x, ...)` directly should additionally AND
      with `!input.mouse_consumed` — `Table` and the example already do.)
- [x] **P1 — Multi-button mouse** (right click, middle click) for context
      menus. `InputState` gained `mouse_right_down/clicked/released` and
      `mouse_middle_down/clicked/released`. Edge fields (`clicked`/`released`)
      are cleared by `end_frame` and zeroed by `consumed()`; held-state (`down`)
      passes through. Example wires `MouseButton::Right` and `MouseButton::Middle`
      from the winit event. 5 tests. (`src/lib.rs`)
- [x] **P1 — Double-click and click-and-hold distinction** (timestamps). Caller-
      owned `ClickTracker` (same pattern as `DragTracker`): `update(&mut
      InputState, time_secs: f64)` writes `InputState::mouse_double_clicked`
      (second press within `double_click_threshold`, default 450 ms; window
      resets after a double so a rapid third click starts fresh) and
      `InputState::mouse_held` (latches after `hold_threshold`, default 500 ms,
      and stays true until release). Both fields cleared by `end_frame` and
      zeroed by `consumed()`. 14 tests; example gains a "dbl/hold" demo button.
      (`src/click_tracker.rs`)
- [x] **P1 — Drag detection on `InputState`** (`is_dragging`, `drag_delta`)
      so widgets stop reinventing it. `InputState` gained `is_dragging: bool`
      and `drag_delta: [f32; 2]`; a caller-owned [`DragTracker`] (mirrors
      `DragCapture`/`ScrollState`/`FocusState`) holds the cross-frame press
      origin + click-vs-drag latch and writes those fields each frame via
      `update(&mut InputState)`. Press-to-drag threshold (default 4px,
      configurable); a still press never drags; `cancel()` aborts; `consumed()`
      and `end_frame()` clear the outputs. Complementary to `DragCapture`
      (ownership) — a window-mover uses both. (`src/drag_tracker.rs`, 13 tests;
      example has a "drag me" box.)
- [x] **P1 — Scroll wheel propagation/capture** with a "consumed" flag for
      overlapping scroll regions. `InputState::scroll_consumed` is set by any
      `ScrollView` that claims the wheel (even at a clamp boundary, so the event
      can't "bubble out" to an outer scrollable). 4 tests: basic consume,
      inner/outer nesting, cursor-outside-inner passes through. (`scroll_view.rs`)
- [x] **P1 — IME / composition** for CJK/accented input. Crate-level done:
      `InputState.preedit`/`preedit_cursor` + `TextInput` renders the inline
      underlined preedit spliced at the caret (`compose_preedit` in
      `src/widgets/text_input.rs`). Game-side winit plumbing
      (`WindowEvent::Ime` → preedit, `set_ime_allowed`/`set_ime_cursor_area`)
      is a follow-up — the game feeds no keyboard/text input to the UI yet.
- [x] **P1 — Keyboard navigation** (Tab/Space-to-activate, arrows in lists).
      Opt-in `.focusable(FocusId)` on `Button` / `Checkbox` / `Slider`: when set
      the widget joins the Tab ring (`ctx.register_focus`), draws a focus ring
      (new `Theme::focus_ring` + `DrawContext::draw_focus_ring`), requests focus
      on click, and is keyboard-operable while focused — Button/Checkbox activate
      on Space/Enter, Slider adjusts on arrows (Left/Down decrement, Right/Up
      increment by `step` or 1/20 range, clamped). `Slider::focusable` takes a
      `FocusId` distinct from its `DragId`. `Tree` gets arrow navigation via a
      `TreeState` nav-ring mirroring `FocusState`: `begin_frame(&InputState)`
      (rising-edge capture), `register_nav` per row, `end_frame(focused: bool)`
      — Down/Up move selection, Right expand-then-descend, Left collapse-then-
      ascend, Enter/Space toggle; gated on `focused` so it can't fight a focused
      text field. The whole tree is one Tab-stop (`TreeState::set_focus_id`). The
      `UiContext` façade wires it all: `text_button`/`checkbox` get auto-ids,
      `slider` reuses its DragId, tree verbs register one reserved `FocusId` and
      draw the ring on the selected row.
- [x] **P2 — Controller / gamepad** input abstraction. Reframed: the lib never
      reads devices (the game fills `InputState`), so this is a device-agnostic
      **navigation-intent** layer, not a device driver. `InputState::nav`
      (`NavInput { up/down/left/right, confirm, cancel, next, prev }`) is read by
      the focus system + widgets instead of raw key names, so keyboard and gamepad
      share one vocabulary. A `NavMap` fills it and is a **required** arg to
      `UiState::begin_frame` / `Frame::new` (can't be forgotten): `KeyboardNav`
      (default binding — arrows→directional, Tab/Shift+Tab→next/prev,
      Enter/Space→confirm, Escape→cancel), `ManualNav` (no-op; you set `nav`
      yourself), or any `Fn(&mut InputState)` closure. `map_keyboard` +
      `map_gamepad(&mut input, &GamepadNav)` OR into `nav` so devices compose
      (`|i| { map_keyboard(i); map_gamepad(i, &pad); }`). `GamepadNav` is a
      game-filled button/d-pad/stick snapshot (south=confirm, east=cancel,
      shoulders=prev/next). Slider reads directional intents (d-pad adjusts a
      focused slider); text/number inputs keep raw keys for caret/submit so a
      d-pad never moves a caret. List Home/End stay keyboard-only.
- [x] **P2 — Explicit `Frame`/`Ui` builder** that consumes input and produces
      a draw list, instead of implicit `end_frame` that callers can forget.
      `Frame::new(&mut state, &mut input, &theme, &KeyboardNav).dt(dt).run(&mut list, |ui| { … })`
      (and `.run_layers(&mut layers, |ui| …)`; sugar `state.frame(&mut input,&theme,&KeyboardNav)`).
      The fourth arg is the required `NavMap` (see the gamepad item above).
      Closure-scoped: runs `UiState::begin_frame` before the build closure and
      `UiState::end_frame` after — the pair can't be forgotten or mis-ordered,
      and the closure's return value is threaded back out. `UiContext` is built
      interactive inside, dropped (firing its push/pop balance checks) before
      `end_frame`. **Per-surface scope by design**: `Frame` does *not* call
      `InputState::end_frame` (that clears per-frame edges and must run once per
      whole app frame, after all surfaces/layers/manual widgets) — that single
      call stays the caller's. `src/frame.rs`; unit tests + doctest.

---

## Text

- [x] **P0 — Real text measurement** via glyphon shaping. Centering today
      uses `len() * font_size * 0.5` in 6+ places; broken for proportional
      fonts, multi-byte UTF-8, non-ASCII. (Teardown ships `UiGetTextSize` for
      this reason.)
- [x] **P0 — Text selection.** Caret state, shift+arrow selection,
      click-to-position-cursor, selection highlight rendering, Ctrl+A select all,
      proper backspace/delete. (`src/widgets/text_input.rs`)
- [x] **P0 — Copy/paste / clipboard hooks.** Closure-based clipboard API on
      `TextInput` (`clipboard_get`/`clipboard_set`). Users wire the platform
      clipboard (e.g. `arboard`). Cut/copy/paste (Ctrl+X/C/V) when closures are
      set.
- [x] **P0 — Font system.** Runtime font loading (`load_font_file`/
      `load_font_bytes` → `FontHandle`), per-`TextBlock` font selection
      (`with_font`/`with_font_opt`), bold/italic/weight (`TextBlock::bold()`/
      `italic()`/`with_weight()`/`with_style()`, threaded through the shape
      cache + measurement), the design's IBM Plex Sans bundled as the default
      `Family::SansSerif` plus IBM Plex Mono as its technical companion behind
      default-on `bundled-font` (`register_bundled_fonts` / `bundled_mono_font`),
      `Theme.font` driving every widget, and the
      Teardown `UiFont(family,size)` push/pop font stack on `UiContext`
      (`font`/`font_size`/`font_family`/`bold`/`italic`/`text_line`).
      cosmic-text's script/glyph fallback is automatic. (Synthetic bold/oblique
      for absent faces is out of scope — cosmic-text selects real faces only.)
- [x] **P1 — Multi-line `TextInput` / textarea.** `TextInput::with_multiline`
      (and the `UiContext::text_area(id, buf, ph, w, rows)` façade): Enter inserts
      `\n`, the value wraps to the field width, Up/Down navigate visual lines with
      a sticky column, Home/End are line-relative, selection renders per line, and
      the field clips + autoscrolls vertically to keep the caret visible
      (`scroll_offset`). Line-aware caret/click via `text_caret_layout`/`CaretPos`.
- [x] **P1 — Text wrapping policy.** `TextBlock::with_wrap(WrapMode)` —
      `None`/`Word`/`Glyph`/`WordOrGlyph` (default `WordOrGlyph` preserves prior
      rendering). Single-line `TextInput` now uses `WrapMode::None` (no silent
      wrap-to-hidden-second-line); multiline uses `WordOrGlyph`.
- [x] **P1 — Ellipsis on overflow.** `TextBlock::with_ellipsis` lays the text
      on one line and truncates with an `…` reserved at the right edge
      (`ellipsize_to_width` in `src/text.rs`); opt-in, no-op when the text fits.
- [x] **P1 — Cursor x-position from real shaping**, not the same broken
      `len*0.5` formula.
- [x] **P2 — Password / masked input.** Done. `TextInput.mask: Option<char>`
      (builders `.password()` → `'•'`, `.with_mask(ch)`): `value` stays plaintext
      while the field *displays* and *measures* one mask glyph per char. Masking
      forces single-line semantics (Enter submits, Up/Down inert) and suppresses
      inline IME preedit so it can't leak. All single-line hit-testing/caret/
      selection geometry runs on the masked display via char-aligned byte mapping
      (`value_to_display_byte`/`display_to_value_byte`). Façade verb:
      `UiContext::password_input(id, buffer, placeholder, w)`.
- [x] **P2 — RTL / bidi exposure** (glyphon supports it; no public knob).
      cosmic-text already runs the Unicode bidi algorithm, so the work was
      exposing the missing knobs and making editing bidi-aware. API:
      `TextDirection { Auto, Ltr, Rtl }` + `TextBlock::with_direction` /
      `TextInput::with_direction` force a base direction (via a leading
      LRM/RLM mark) for direction-neutral content. `TextAlign` gained
      direction-relative `Start`/`End` (default is now `Start`, byte-identical
      to the old `Left` default; `Left`/`Right` are absolute). New shaping
      primitives: `text_visual_layout` → `Vec<VisualGlyph>` (visual-order,
      bidi-level-tagged), the pure `selection_rects` (bidi selections split
      into multiple visual rectangles), `visual_caret_neighbor` (visual
      Left/Right caret movement), and `visual_caret_pos`/`VisualCaret`
      (edge-correct caret rendering). `text_caret_layout` is now
      direction-aware. Single-line `TextInput` is fully bidi-precise (visual
      caret movement + edge-correct caret + multi-rect selection); multiline
      stays LTR-correct (multiline RTL caret edge-precision is a documented
      limitation, alongside direction-boundary caret affinity).
- [x] **Vertical (stacked) text** for JP-style labels (ad-hoc, not on the original
      backlog). API: `TextBlock::with_vertical()` stacks each grapheme cluster on
      its own row, top-to-bottom, centered within the column; row pitch is the
      block's `line_height`. `TextMeasurer::measure_vertical(text, font_size)`
      returns the `(column_width, stacked_height)` for layout. cosmic-text has no
      writing-mode API, so this lays the string out one cluster per buffer line
      (`vertical_stack_string`) and lets cosmic's existing line stacking + manual
      in-column centering do the rest — zero new rendering code, glyphs stay
      upright. Scope is casual upright stacking (correct for full-width kana/kanji;
      Latin stacks per-letter), **not** true CJK `vertical-rl` (no vertical glyph
      variants / rotated kana-punctuation / tate-chu-yoko / right-to-left columns),
      and labels only (no vertical `TextInput` editing). `with_align` +
      `with_max_width` position the whole column horizontally within the slot
      (`Start`/`Left`, `Center`, `End`/`Right`), mirroring horizontal alignment.
- [x] **Single-line text-input selection/caret vertical centring.** The
      selection highlight and caret band are centred on the field box rather than
      anchored at the text line-box top (which is tuned to baseline-place glyphs,
      so the band rode ~0.25em high over the text). Multiline keeps its per-line
      tops. Gallery now shows both an LTR and an RTL selected field for contrast.

---

## Theming / Styling

- [x] **P0 — DPI / scale factor** propagated through renderer; affects
      glyphon resolution, vertex output, layout. Teardown's `UiScale` exists
      (~1.2k mod calls). `UiRenderer::render`/`render_layers` take a
      `scale_factor`; the ortho is built from the logical size while the
      framebuffer stays physical (MSDF text self-sharpens via `fwidth`).
- [x] **P1 — Glyph grid fitting, so small text isn't fuzzy.** A distance field
      is positioned continuously, so a stem landing between two pixel columns
      was antialiased across both: correct coverage, but two grey columns where
      a browser shows one solid one. Measured on the gallery, an `l` stem was
      `69 | 82` against a 150 ink peak; since neighbouring glyphs rarely share a
      fractional offset, some came out crisp and some grey, and that
      inconsistency is what read as fuzz.
      `UiRenderer::set_glyph_snap(GlyphSnap)` now rounds glyph origins onto the
      **device** pixel grid (composed with the view origin and DPI scale, so
      HiDPI and scrolled views stay aligned): `Off`, `Baseline` (baseline only —
      what FreeType's `hintslight` does, and the default), and `BaselineAndStem`,
      which also aligns each glyph's *ink* left edge, not its pen. Most letters open
      with a vertical stem, so that lands the stem on the grid — the same trick
      FreeType's autohinter plays on the left sidebearing. The same `l` stem is
      now `12 | 140`. Needed a new `GlyphMetrics::ink_left_em` (tile bounds
      include SDF padding, so `left_em` is not the ink edge).
      Snapping only translates a glyph; it can't rescale the outline the way a
      hinting program does, so cap-height and x-height still land where they
      land. Costs: advances quantise (spacing bunches slightly at small sizes),
      text sliding by sub-pixel amounts steps rather than glides, and carets /
      selection rects come from the *unsnapped* measurer so they can sit up to
      half a pixel off their glyph.
      Tried and rejected: **raising the field resolution**. Published SDF/MSDF
      comparisons benchmark at 64 texels/EM and we generate at 40, so this looked
      like free headroom. Measured properly — `DEFAULT_REF_PX` 40 → 64 with
      `DEFAULT_PX_RANGE` 12 → 20 so the ratio, and therefore effect reach, held
      constant — it left mid-tone text pixels unchanged (partial/full 7.75 →
      7.74) and narrowed horizontal edges ~6%, for ~1.6x tile area and ~20% more
      glyph generation time. Indistinguishable at 6x zoom, so both constants stay
      where they were. Softness at UI sizes is a positioning problem, not a
      sampling-rate one.
      (A first pass at this appeared to show an 11% win; that was an artifact of
      a parallel colour-pipeline change landing between the two renders. The A/B
      above was re-run back-to-back under one pipeline.)
      Not attempted: subpixel (ClearType-style) antialiasing, the only thing
      that genuinely triples horizontal resolution. It needs per-channel alpha,
      and the offscreen layer `composite.rs` uses for `*Srgb` targets is a single
      RGBA texture whose alpha the composite pass divides by, so it can only
      carry one. That would mean rendering at 3x horizontal resolution and
      resolving per channel, plus a text mask to keep colour fringes off chrome.
- [x] **P1 — Real font hinting, by generating the field from a hinted outline.**
      `GlyphSnap::Baseline` could only *translate* a glyph, so rounding its
      baseline pushed cap-height and x-height off the grid — the gallery's `P`
      sharpened at the stem bottom while its top fell from 144 to 112. Proper
      grid fitting has to move control points, which is size-specific, which a
      size-independent distance field cannot be.
      So hinted fields are now generated per size and keyed by it:
      `GlyphSizing::{Scalable, Hinted(device_px)}` in `MsdfGlyphAtlas`, fed by
      `glyph_msdf::generate_hinted_glyph_msdf`. `skrifa` (already in the tree via
      cosmic-text, and carrying FreeType's TrueType interpreter *and* its
      autohinter with blue zones) hints the outline; an `OutlinePen` collects it
      into an `fdsm::Shape`; from there it shares the whole existing pipeline —
      same cleanup, edge colouring, shader, quads, effects.
      Hinting runs in `SmoothMode::Light` with `preserve_linear_metrics: true`:
      vertical grid fitting only, advances untouched. That is what browsers do on
      Linux (`hintslight`), and it means this costs *nothing* in letter spacing —
      measured, the horizontal ink profile correlates 0.9997 with the unhinted
      render, versus the visible bunching `GlyphSnap::BaselineAndStem` causes.
      Measured: a hinted `x`'s x-height and baseline land 0.000px off the pixel
      grid, against 0.423px unhinted; the gallery's horizontal-edge spread went
      15.29 (nothing) → 12.17 (snapping) → 8.40 (hinting), a 45% total
      improvement, and the `P`'s bowl edges became clean single rows.
      Switches: `UiRenderer::set_glyph_hinting(bool)` (on by default; needs
      `GlyphSnap` ≠ `Off`, since a hinted outline is fitted to a grid the glyph
      then has to land on). `HINTED_OVERSAMPLE = 3` field texels per screen pixel
      — 2 is too coarse to resolve the fit and scores *worse* than no hinting,
      past 3 buys nothing and eats the distance ramp that outlines reach into.
      `MAX_HINTED_PX = 20`, above which a stem is wide enough that misalignment
      does not show.
      Cost, and the thing to watch: one atlas entry per glyph per distinct device
      size. Printable ASCII at four sizes grows the atlas one step to 2048²
      (16 MiB) — there is a test pinning that budget — and glyph generation runs
      per size, so `TextRenderer::prewarm_ascii` now takes the sizes to warm.
      Keep the set of text sizes small.
- [x] **P1 — Multiple fonts / sizes / weights** (see font system above) —
      per-`TextBlock` family/size/weight/style, `Theme.font`, and the
      `UiContext` font stack all land this.
- [x] **P1 — Per-widget style override** without copying the whole `Theme`.
      Added a no-clone **style resolver** (`src/style.rs`): `StyleKey` (one
      variant per theme field + `Custom(u64)` name-hash), `StyleValue`
      (`Color`/`Scalar`), `StyleOverlay` (caller-owned sparse override set), and
      `StyleResolver` (precedence: overlay → theme). Every widget now resolves
      style through the resolver — `DrawContext` carries an optional
      `&StyleOverlay` (`ctx.color(key)`/`ctx.scalar(key)`, set via
      `DrawContext::with_style(&overlay)`); bare-`&Theme` widgets/free-fns
      (`Panel`, `ProgressBar`, `Tabs`, `Table`, `Tooltip`, `List`, `ScrollView`,
      `label`/`title`/…) now take `&StyleResolver`. `UiContext` gained a scoped
      style stack (`set_style`/`set_style_color`/`set_style_scalar`/`clear_style`,
      pushed/popped with `push`/`pop` like the tint/font stacks) so a subtree
      restyles without a theme clone. No-overlay path is value-identical to the
      old `theme.<field>` reads.
- [x] **P1 — Extensible theme** (typed style map / `HashMap<StyleKey,
      StyleValue>`) so custom widgets don't need core changes. `Theme` keeps its
      flat typed fields as the source of truth and bridges them through
      `Theme::get`/`set(StyleKey, StyleValue)`; a `custom: HashMap<u64,
      StyleValue>` map holds mod-defined keys. `StyleKey::custom(name)` addresses
      them by FNV-1a name-hash (no global interner). A custom widget can carry
      its own keys via an overlay or `Theme::register_style`.
- [x] **P1 — Hover/press animation clock + transitions / easing.**
      egui-style "animate toward the resolved color": each frame a widget
      resolves its discrete target color and the clock eases the *displayed*
      color toward it, re-basing when the target changes (no muddy multi-state
      blend). `src/animation.rs`: `AnimationState` (caller-owned, dt-driven,
      keyed by `(u64 id, AnimSlot)`), `Easing{Linear,EaseIn,EaseOut,EaseInOut}`,
      and public `ease`/`lerp`/`lerp_color` (endpoint-snapping). Duration is a
      themeable scalar — `Theme::animation_duration` (default `0.0` since the
      Forge "no fades" decision; was `0.12`) /
      `StyleKey::AnimationDuration`, overridable per-subtree via `StyleOverlay`;
      `0.0` snaps. Seam: `DrawContext::with_animations(&mut AnimationState)` +
      `ctx.animate_color(id, slot, target)` / `animate_scalar(...)` (resolve
      duration, ease-out; return `target` unchanged when no state is attached →
      byte-identical to the instant path). Raw widgets opt in with `.animated(id)`
      — adopted in **Button** (bg + border), **Checkbox** (box fill + hover
      overlay alpha), **Tabs** (per-tab bg + label, sub-key
      `base_id.wrapping_add(i)`). Façade auto-wires it: `UiState.anim` ticked by
      `begin_frame(input, theme, dt)`, and `text_button`/`checkbox` pass
      `.animated(auto_id)` + the shared state, so interactive-mode apps get
      hover/press easing for free. Hard invariant held: with no state (or
      `dt`/`duration == 0`) every drawn value is byte-identical, so existing
      tests + the gallery stayed green. Gallery: "Hover animation (easing)" ramp
      samples the ease-out curve at t∈{0,.25,.5,.75,1}. Other raw widgets adopt
      the same `.animated(id)` pattern as needed.
- [x] **P2 — Theme stack** (push tint/color), tied to A5/D8 above. Done — landed
      with the `UiContext` scope stack: `push()`/`pop()` save & restore the
      transform, **tint**, align, font, **style overlay**, and clip/window scopes
      together. Scoped setters: `set_style_color`/`set_style_scalar`/`set_style`
      (per-`StyleKey` overrides layered overlay→theme via `StyleResolver`) and
      `color`/`color_filter` (DrawList tint set/multiply, baked into every
      vertex/instance/text at push time). Tested
      (`style_override_recolors_button_chrome_and_pops_with_frame`,
      `color_replaces_tint`, `color_filter_multiplies_tint`, `push_pop_*`) and
      shown in the gallery "Styling / overrides" section.
- [x] **P2 — Move semantic policy out of theme.** Done. The theme now supplies
      only a palette; the *policy* mapping state→palette is caller-owned (progress)
      or a trivial themeable mapping (severity).
      - **Progress:** extracted the hardcoded `<0.25/<0.5` banding into a
        caller-owned `ProgressFill` policy: `ProgressFill::Stat { low, medium }`
        (default `{0.25, 0.5}` — preserves prior behavior, thresholds now named &
        tunable) or `ProgressFill::Solid(StyleKey)` for neutral progress where low
        isn't "bad". Set via `ProgressBar::with_fill(..)`; the value→color decision
        is no longer baked into the widget/theme.
      - **Severity:** added themeable `StyleKey::Info/Success/Warning` (+ matching
        `Theme.info/success/warning` fields; `Error` reuses the existing color), so
        `Banner`/`ToastStack` colors resolve through the style system
        (`Severity::style_key()` → `StyleResolver::color`) and a `StyleOverlay`/
        custom `Theme` can recolor severities. `Severity::accent()` kept as the
        resolver-free default, kept in sync with the default theme palette.

---

## Game / Teardown-Specific

- [x] **P0 — Lua-binding-friendly facade** (`UiContext` with state stack)
      that backs `UiText`/`UiTextButton`/`UiImageBox`/`UiSlider`/etc. as
      stateful immediate-mode calls. `UiContext` (push/pop,
      translate/rotate/scale, align/center, color/color_filter, place_rect,
      quad/rounded_rect/text_block) plus the font stack landed earlier; the
      interactive mode (`UiContext::interactive`/`interactive_layers` +
      caller-owned `UiState`) now provides the auto-advancing stateful verbs
      `text`/`text_button`/`slider`/`checkbox`/`image_box`/`text_input`.
      Remaining: UI sound hooks (tracked separately below).
- [x] **P0 — World-space UI** (`UiWorldToPixel`/`UiWorldToScreen`) for
      in-world labels, damage numbers, health bars over NPCs.
      `projection::world_to_screen`/`world_to_screen_na` project a world
      point to UI pixel space (None behind the camera).
- [x] **P1 — Mod-friendly *style* registration.** `register_style(name,
      value)` landed: `Theme::register_style(&mut self, name, StyleValue)` +
      `Theme::style(name) -> Option<StyleValue>` store/read custom keys by
      name-hash (and `StyleOverlay` can carry them per-subtree). The custom-widget
      half is split out to P2 below.
- [x] **P1 — `UiMakeInteractive` / hit-zones independent of draw** for
      sensors over 3D things. `HitZone` (`src/widgets/hit_zone.rs`) is the
      deliberate draw-free widget: `HitZone::new().test(rect, &input) ->
      HitZoneOutput` reports `hovered`/`pressed`/`clicked`/`released`/
      `right_clicked`/`middle_clicked`/`double_clicked`/`held`/`scroll_delta`/
      `local_pos` over a screen-space `Rect` without touching any `DrawList` — so
      it lays over regions this UI didn't paint (a 3D viewport, a
      `world_to_screen` rect). Takes a plain `&InputState` (nothing for a
      `DrawContext` to carry); honors `InputState::mouse_consumed` for layer
      capture; reports only (never sets `mouse_consumed`) like the other
      per-layer widgets — gate world-picking on `!out.hovered`. `.enabled(false)`
      makes it inert. Façade verbs: `UiContext::hit_zone(w, h)` (flow-placed
      cell, auto-advances) and `UiContext::hit_zone_at(rect)` (explicit screen
      rect, no advance) for absolute sensors.
- [x] **P2 — Cursor state control** (`UiSetCursorState`, I-beam over text).
      Windowing-agnostic `CursorIcon` enum (Default/Pointer/Text/Grab/Grabbing/
      ResizeHorizontal/ResizeVertical/NotAllowed) + caller-owned `CursorState`
      accumulator (`request`/`resolve`/`take`/`begin_frame`, priority-arbitrated
      so an active `Grabbing` beats a stray `Pointer`). Widgets request via a new
      `DrawContext::with_cursor`/`request_cursor` seam (mirrors `with_animations`;
      no-op when unset): TextInput/NumberInput field → Text, Button/Checkbox/
      Dropdown → Pointer, Slider/DragHandle → Grab/Grabbing. The app reads
      `CursorState::resolve()` after the frame and maps it to its windowing API;
      `examples/hello_ui.rs` shows the winit `set_cursor` mapping. (Widgets that
      take raw `list`/`style`/`input` rather than a `DrawContext` — Tabs,
      ImageButton, the dropdown open-list — and the pure-hit-test HitZone have no
      seam and are left to the caller.)
- [x] **P2 — Backdrop blur** (`UiBlur`) for menu screens.
      `UiRenderer::blur_backdrop(device, queue, encoder, target, &Backdrop{view,size},
      region: Rect, viewport, scale_factor, &BlurParams{radius, downsample, tint})`.
      Separable two-pass Gaussian over an **app-provided** scene `TextureView`
      (the renderer never samples its own framebuffer, so blur isn't a `DrawList`
      record — the data layer stays GPU-handle-free). Pass A blurs horizontally
      scene→downsampled intermediate; pass B blurs vertically intermediate→target
      over the region's NDC rect (alpha-blended, so a darkening `tint` is a scrim).
      Pipeline built lazily on first call (`new` unchanged). Frame order:
      render scene → `blur_backdrop(region)` → `render(panels)` on top. Pure
      geometry/weight helpers unit-tested; GPU readback test (`tests/blur.rs`)
      asserts a sharp edge gets smeared and wider radius widens the band; gallery
      "Backdrop blur (UiBlur)" section shows a frosted-glass PAUSED menu.

---

## Testing & Docs

- [x] **P1 — Widget tests.** Every widget module has `#[cfg(test)]` with
      headless `DrawList` tests; `text_input.rs` alone has 20+ tests, and
      `draw_list.rs`, `scroll_view.rs`, `button.rs`, `dropdown.rs`, etc. all
      have test suites. The TODO description was stale — tests existed at the
      time the repo was extracted from citybuilder and audits hadn't caught
      them. (Confirmed 2026-04-27: every `src/widgets/*.rs` except `mod.rs`
      has `#[cfg(test)]`.)
- [x] **P1 — `examples/` directory with at least one runnable wgpu
      example.** `examples/hello_ui.rs` opens a window and renders a panel +
      button + icon + nine-slice + text via `UiRenderer`.
- [x] **P2 — Rustdoc on all public types.** Done: enabled crate-level
      `#![warn(missing_docs)]` (lib.rs) as a permanent guard and documented all
      314 previously-undocumented public items across 26 modules (text, layout,
      theme, style, render/*, every widget, lib/ui_context/affine/layer). Also
      fixed every `cargo doc` intra-doc-link warning (renamed/stale paths
      qualified, private-item links demoted to code spans, one stale button
      example updated to the current `draw(rect, &mut ctx)` API). `cargo doc
      --no-deps` and `cargo build --all-targets` are both warning-clean.
- [x] **P2 — README quickstart, widget gallery, architecture overview.**
- [x] **P2 — Bench suite** (`benches/`) for hot paths (text shaping, draw
      list construction, layout, interactive widgets, scroll view, list, table,
      UiContext facade, animation).
- [x] **P2 — Gallery leaves stale section PNGs behind.**
      `save_gallery_images` (`tests/widget_gallery.rs`) used to wipe only
      `test_output/widget_gallery/components/`, so a renamed section kept its
      old file (found 2026-09-24: `menubar.png` from 09-20, now
      `menubar-01-menu-bar-html-states.png`). Closed: it now removes the whole
      `test_output/widget_gallery/` directory before writing.

---

## Suggested 1.0 Roadmap (in priority order)

1. **Renderer + atlas** — ship a working `UiRenderer` and texture atlas; the
   crate currently can't actually draw quads/sprites/nine-slices.
2. **Rounded rects + lines + clip stack** — foundational primitives that
   unlock proper-looking UI and scroll views.
3. **Matrix-stack `UiContext`** (push/pop/translate/align/color) — required
   for Teardown port, dramatically improves widget ergonomics.
4. **ScrollView + modal/popup layer** — enables dropdown, color picker,
   drag handle, etc.
5. **Real text editing**: focus model, full key events, selection,
   clipboard.
6. **Font system + DPI scaling.**
7. **Dropdown, Image, ImageButton** — closes biggest widget gaps.
8. **Real text measurement** (glyphon-backed) — fixes alignment everywhere.
9. **Layout: min/max, alignment, content-driven children.**
10. **Widget API unification + widget tests + runnable example.**

Beyond 1.0: world-space UI, sound hooks, mod registry, color picker,
collapsing header, blur backdrop, controller input.

---

## 2026-06-17 — UiContext verb coverage

Added `UiContext` façade verbs for previously-unwrapped widgets:

- **Non-interactive themed:** `separator()`, `progress_bar(value, w)`,
  `banner(severity, message, w)`, `group_begin(title, w, h) -> Rect`,
  `panel(w, h)` — draw through `StyleResolver` + auto-advance.
- **Interactive:** `tabs(labels, active) -> Option<usize>`,
  `pressable(key, w, h, content) -> bool` (was `image_button_key` /
  `image_button_sprite`),
  `color_picker(id, &mut hsva, w) -> ColorPickerOutput`,
  `drag_handle(id, w, h) -> DragHandleOutput`.
- **ScrollView:** `scroll_begin(w, h) -> Rect` / `scroll_end()` pair using
  existing `UiState::scroll`.
- **Dropdown:** `dropdown(id, options, selected, w)` using existing
  `UiState::dropdowns`. Layer lifecycle wired into
  `UiState::begin_frame`/`end_frame` + new
  `UiState::push_dropdown_layer`/`draw_dropdown_layer`.

**Convenience state:** added `toasts: ToastStack` and `tooltips: TooltipLayer`
to `UiState`.

**Not added as verbs (closure-based, keep raw widgets):** `List`, `Table`.

---

## 2026-07-03 — daemon-enabling APIs

Changes driven by the notification-daemon integration audit, each closing a gap
the daemon would otherwise work around:

- **Raw-RGBA image loader (`load_image_rgba8`).** The decode-free sibling of
  `load_image_bytes`: inserts already-decoded RGBA8 pixels under a key into both
  the atlas *and* the image cache (so `has_image`/`image_size`/`unload_image` see
  it). The daemon already holds decoded icon pixels, so this avoids a pointless
  RGBA→PNG→decode round-trip per notification. (`UiRenderer::load_image_rgba8`;
  `load_sprite_rgba8` remains the cache-bypassing out-of-band path.)
- **Atlas eviction / reclaim.** `SpriteAtlas` is now tombstone-based
  (`Vec<Option<StoredSprite>>` + a free-list): `remove(id)` frees a slot (its
  pixels reclaimed, the index recycled by the next load) without shifting or
  renumbering any other `SpriteId`. `compact()` repacks the live sprites into
  fresh shelves, reclaiming shelf fragmentation while preserving every id — safe
  because atlas regions are pixel rects re-derived into UVs every render and a
  dirty atlas triggers a full re-upload (the invariant `try_grow` already relied
  on). `UiRenderer::unload_image` now frees the slot (previously it leaked the
  pixels); `UiRenderer::compact_atlas()` defrags on the caller's schedule;
  `UiRenderer::atlas_size()` exposes the texture dims for monitoring. This is
  what keeps a long-running daemon's one-off-icon churn from climbing the atlas
  to its 4096² panic cap.
- **`NumberInput` display formatter.** `NumberInput::with_formatter(fn(f64) ->
  String)` (e.g. zero-padding `7` → `"07"` for an HH field) and
  `with_parser(fn(&str) -> Option<f64>)` (when the display text isn't directly
  `f64`-parseable; bypasses the default numeric sanitize so the parser owns
  validation). Formatter-only keeps the default sanitize + parse path. The
  positional `number_input` façade verb is unchanged (already at the
  too-many-arguments limit) — zero-padding uses the raw widget, the architecture's
  "full control" path.
- **Enabled/disabled subtree scope.** `UiContext::enabled_scope(enabled, |ui| …)`
  / `disabled_scope(|ui| …)` — egui's `add_enabled_ui` analogue. Self-balancing
  (closure-scoped `push`/`color_filter`/`pop`): when disabled, gray-tints the
  block and feeds every interactive verb an inert `InputState::consumed()` clone
  via a per-frame `input_disabled` flag consulted at the per-widget input-clone
  points (`localize`, `hit_zone`, `hit_zone_at`, `scroll_begin`/`end`). First
  closure-based scope verb in the file, chosen for RAII balance; nesting is
  absolute (an inner `enabled_scope(true)` re-enables, restored on exit).


---

## 2026-08-02 — Layout inspection ("debug mode" for agents)

Motivation: positioning bugs — a widget off-screen, overflowing its container,
clipped away, or misaligned by a fraction — were invisible. There was no way to
ask the library *what it actually drew*, and the only way to look at a frame was
the headless-PNG recipe copy-pasted across ten test files. Agents in particular
had no way to check their own work.

- [x] **Debug scopes on `DrawList`.** `push_debug_scope(name)` /
  `push_debug_scope_rect(name, rect)` / `pop_debug_scope()` /
  `debug_scopes()` / `debug_scope_depth()` / `truncate_debug_scopes(depth)`,
  plus `DebugScope` and `PrimCounts`. A scope records the *buffer lengths* at
  push and pop; because every geometry buffer is append-only, that delimits a
  contiguous span in each one. **No primitive method or widget changed**, and
  the cost is zero unless a scope is pushed. `color_cmds` is deliberately not
  spanned — `push_chrome_instance` merges runs by mutating its last element, so
  it is the one buffer that is not append-only.
- [x] **`DrawList::dropped_degenerate()`.** Counts primitives rejected by a
  non-positive size/radius/thickness guard (11 call sites). This is the only
  evidence that an element *collapsed*: `quad` and friends return early on a
  degenerate rect, so a width computed as `available - padding * 2` that went
  negative leaves nothing at all in any buffer. Spanned by scopes.
- [x] **`src/debug.rs` — `DebugReport`.** `from_draw_list` / `measured` /
  `from_layers` / `measured_layers` build a named, nested tree of world-space
  bounding boxes ordered by `RenderPass` (buffer order is *not* Z order — the
  renderer draws nine-slices → colour → icons → MSDF icons → text). Renders as
  an indented tree via `to_text()` or as JSON via `to_json()` (hand-rolled; no
  serde dependency), or straight to disk with `write_to_dir()`. Un-scoped draws
  still appear, named on a best-effort basis (a text block by its own content,
  an icon by its atlas key) and nested by geometric containment, with the report
  stating how many names were inferred.
- [x] **Lints + `assert_clean()`.** `Problem` / `Severity` / `LintConfig`, each
  finding carrying its coordinates and a `hint()` explaining the likely cause.
  Defaults are tuned to be silent on correct UIs: `partially_clipped` and
  `sibling_overlap` are off (a scroll view and a panel background respectively
  do those by design), `partially_off_screen` is off (toasts animate in from
  off-screen), and `near_miss_alignment` only compares *named* siblings — a
  panel's own border quads sit a pixel apart by construction. `assert_clean()`
  guards on `Error` only; warnings cover the merely suspicious.
- [x] **`near_miss_alignment` tightened to what it can actually claim.** It is
  the one lint asserting *intent* — that one piece of layout code placed these
  and meant their edges to match — so it now requires (a) the parent to be a
  **scope**, since an inferred parent can be a bounding box around unrelated
  shapes, (b) the elements to be **stacked along the other axis** from the edge
  compared, since the `left` edges of a row are deliberately different numbers,
  and (c) at most **one finding per element per axis**, preferring the origin
  edge, since a dropped element has a wrong top, bottom *and* centre for one
  reason. Loose soup geometry is also barred from adopting children in
  `nest_by_containment`: it is aggregated per scope, so its rect is a box drawn
  around disjoint triangles, and in the gallery that one node spanned the whole
  4482px page and adopted 309 others. Took the gallery from 15 alignment
  findings — all false — to zero, without loosening `align_max`, which would
  have blinded the lint to exactly the 1–2px errors it exists to catch.
  `tests/alignment_gallery.rs` is the tuning fixture: six labelled cases, two
  meant to fire and four meant to stay quiet, rendered to a readable PNG.
- [x] **`DrawList::push_clip_viewport(rect)` / `viewport_clips()`.** A clip that
  erases an element is a layout bug when the clip is a hard boundary (a window,
  a panel) and *the entire point* when it is a viewport — a scroll view hides
  the rows either side of its window on every frame it works correctly. Only the
  pusher knows which it meant, so `ScrollView::begin`, `Dropdown`'s option list
  and multiline `TextInput` now say so. The report tags nodes a viewport removed
  with an `off-viewport` effect (so they are still visible in the tree, with the
  reason) and skips them in the `fully_clipped` lint; what is left is content
  that missed its container, which is now an `Error`. Sticky through nesting:
  a node's clip is the whole stack intersected, so anything inside a viewport
  carries a clip contained by it however deep. Took the widget gallery from 33
  `fully_clipped` warnings to **zero problems across 863 nodes**.
- [x] **`TextMeasurer::measure_block` / `DrawList::measure_block`.** Measures a
  `TextBlock` as it will actually be laid out — font, weight, style, wrap, and
  `vertical` included. The existing `measure*` methods hard-code most of those,
  so they report the wrong size for any bold, italic, custom-font, or stacked
  block.
- [x] **`TextMeasurer::measure_block_ink` / `DrawList::measure_block_ink`.**
  `(top, bottom)` offsets of the real glyph **ink** below a block's top edge, or
  `None` when nothing inked. `measure_block` reports the *slot* a block reserves
  (advance × line box); this reports what lands on screen, and the two differ by
  design — `vcentered_text_y` slides the whole line box up so the glyphs' optical
  centre hits the row centre, so a correctly centred label's line box always
  pokes out of its row. The report measured the box and called it ink, which
  turned every centred label in the gallery into a 1.92px overflow. Per glyph the
  band is `baseline − y_max` … `baseline − y_min` of its outline box, faces
  parsed once per run rather than once per glyph, cached separately so the
  drawing path never pays for it.
- [x] **`Rect` helpers.** `right`, `bottom`, `is_empty`, `union` (empty operands
  contribute nothing, so it folds), `contains_rect(other, tolerance)`
  (edge-inclusive), `inset`.
- [x] **`UiContext` integration.** `push_debug_scope(name)` / `pop_debug_scope()`
  / `debug_scope(name, |ui| …)`, scopes closed by the enclosing `pop()`, and a
  `Drop` balance assert alongside the existing ones. `window_begin` opens a scope
  declaring its rect; `window_begin_named` gives it a real name. The app-facing
  verbs take a **name only** — see the widget-declaration item below for why.
- [x] **Widgets declare their own allocation.** Every widget entry point opens
  `push_debug_scope_rect(Type("label"), rect)` around its body, so the box layout
  handed it is checked without anyone opting in. Rect declaration is a
  widget-implementor concern: an application passing coordinates to a debug verb
  is absolute positioning in disguise, duplicating a number layout owns and free
  to go stale. Took the gallery from 861-of-863 inferred names to 143 real widget
  scopes.
- [x] **`src/render/capture.rs`.** `capture_draw_list` / `capture_layers` /
  `write_png` need no async runtime (`Device::poll(Maintain::Wait)` is
  synchronous) and are always available; `HeadlessGpu` sits behind the
  **default-on** `headless` feature. Both non-obvious steps are handled: the
  `LoadOp::Clear` pass `UiRenderer::render` does not do, and the 256-byte
  row-alignment de-pad that otherwise shears the image.

### Bugs this immediately found and fixed

Running the report over the widget gallery reported 11 elements drawn entirely
off-screen. All were one root cause: **`place_rect` returns *world* space, but
`DrawList` re-applies the active transform at push time.**

- [x] `panel`, `separator`, `progress_bar`, `banner`, `group_begin` passed the
  world rect straight to a widget, double-applying the translation and placing
  the widget at twice its intended offset. Fixed with a new private
  `place_local`; the interactive verbs already localized correctly.
- [x] `scroll_begin` had the same bug, plus its scrollbar hit-test compared a
  world-space pointer against a local-space rect. It now localizes, storing the
  begin-time inverse for `scroll_end` (which draws *after* `ScrollView::end`
  pops the transform).
- [x] `scroll_begin` advanced the layout cursor *before* the caller's content was
  drawn, pushing that content out of the viewport it was supposed to sit inside —
  and `ScrollView::end` then popped the transform, discarding the advance so
  nothing after the scroll region moved either. The advance is now in
  `scroll_end`. The gallery's scroll cell rendered completely empty before this.

---

## 2026-09-21 — Recursive menus

- [x] **P0 — Arbitrary-depth MenuBar and ContextMenu submenus.** Both widgets
  traverse `MenuItem::children()` to `MAX_MENU_DEPTH = 8`, retain per-level
  highlight/scroll state, report full-path activation ids, place overlapping
  Auto-flipping flyouts and unwind with Left/Escape. Current-pointer hover opens
  parents immediately and closes descendants on leaves/departure, while a
  safe-triangle protects diagonal entry; the triggering frame lays out and paints
  the child so event-driven hosts need no incidental mouse move. Path-scoped row
  and blocker IDs prevent retained sibling response leaks; `begin_frame_with_dt`
  remains compatible while hover is time-independent; `open_levels`,
  `set_open_path`, and `depth_truncations` expose bounded context state. Right on
  any menubar leaf switches top-level menus and collapses to root. The gallery shows nested chains
  for both widgets.

## 2026-09-15 — Menubar (one level), and a renderer bug it surfaced

Design: `docs/design/menubar.md` (phases 1–2 landed).

- [x] **P0 — Menubar widget, one level.** `src/widgets/menubar/`
  (`mod`/`model`/`placement`/`state`/`paint`/`tests`), re-exported from the crate
  root as `MenuBar`, `MenuBarState`, `Menu`/`MenuItem`/`MenuItemId`/`MenuBarId`,
  `MenuTrigger`, `Accelerator`/`Key`/`Modifiers`/`AccelPlatform`, `SubmenuSide`,
  `ActivatedItem`, `MenuLayers`, `MenuDrawEnv`, plus `place_popup` and
  `blocker_regions` as pure, unit-testable helpers.
  Per-frame contract (all caller-owned state, no globals):
  `state.begin_frame(&mut input)` → `state.push_open_layers(&mut layers)` →
  `layers.input_for_base(&input)` → `bar.draw(rect, &mut state, &mut ctx) ->
  MenuBarOutput` → `state.draw_open_layers(&mut layers, slots, menus, &mut env)
  -> Option<ActivatedItem>` → `state.end_frame(&mut focus)` (before
  `FocusState::end_frame`).
  The bar claims the nav intents it acts on by zeroing them in the shared
  `InputState` at frame-top, so a focused widget later in the frame never sees an
  edge the menu handled; Tab is never claimed. An open chain registers a
  full-rect blocker per column and a viewport blocker that excludes the bar strip
  (so the labels stay live for hover-to-switch); both are registered as
  `InteractionScene` regions as well, because the scene dispatches among
  registered regions only. Three new style scalars: `MenuRowHeight`,
  `MenuItemMinWidth`, `MenuAccelGap`. 46 unit tests; a `widget_gallery` row
  (strip + File's open column: accelerators, separator, check mark, submenu
  chevron, disabled row), seeded through the real input path.
- [x] **P0 — Two or more `UiRenderer` passes recorded into one submit corrupt
  each other's geometry.** FIXED. `UiRenderer::begin_frame` is the explicit frame
  boundary: call it once per frame — before the first `render`/`render_layers`
  whose passes reach the GPU through one `queue.submit` — and it resets every
  per-frame arena (colour vbo/ibo, icon/chrome/circle/nine instance buffers, text
  vbo, and the new uniform arenas) plus `RenderStats`, and runs the sustained-
  pressure observation for the previous frame. `prepare_frame` became
  `prepare_pass` and resets nothing.
  Each pass also gets its **own ortho uniform slot** now, via
  `src/render/uniform_arena.rs` (`UniformArena`: dynamic-offset slots at
  `min_uniform_buffer_offset_alignment` strides over one growable
  `UNIFORM|COPY_DST` buffer, bind group rebuilt on growth, replaced buffers
  retained). This covers `UiRenderer`'s five pipelines, `TextRenderer` (whose
  public `resize` grew `&Device`/`&Queue` and now reserves the pass's slot), and
  `Blur` (whose two A/B buffers became an arena, so repeated `blur_backdrop`
  calls in one submission keep their own radius/tint — verified by a new
  `tests/blur.rs` case). A forgotten `begin_frame` is loud, not silent: arenas
  grow, reallocations trip the pressure warning, and a one-shot warning fires the
  first time one frame's arena crosses 64 MiB.
  Permanent regression tests in `tests/multi_pass_render.rs` (two renders per
  submission across every primitive family; `render_layers` + `render`; a second
  pass with a *different viewport* drawing with its own projection; a second
  identical frame reallocating nothing), the two-`blur_backdrop` case in
  `tests/blur.rs`, and three arena unit tests in `uniform_arena.rs`. All in-tree
  callers (capture helpers, `hello_ui`, `benches/ui_stress`, every GPU test, the
  gallery's two submission groups) declare the boundary. The gallery PNG now
  shows the previously-missing base-layer fills (Rounded-rect cell, scroll-view
  row stripes, the menubar's open-label Accent fill).
  (Diagnosis kept for the record: `prepare_frame` reset the cursors on every call
  while `Queue::write_buffer` only landed at `submit`, so all passes wrote the
  same byte ranges and every recorded draw read the last write. It was visible in
  the gallery as missing *base-layer* `quad`/`rounded_rect` fills while
  popup-layer chrome rendered fine, and pre-existing at HEAD; the GPU suites
  never caught it because each rendered exactly one pass.)

---

## 2026-09-15 — "4a" default theme + the design-folder widget set

Source: the `UI System Default Look/` design folder (4a sheets). Two halves:
restyle everything that existed to the design language, then implement the
designed components we didn't have. Fantasy Theme sheet intentionally ignored.

### Theme retokened to the 4a design language

- [x] **Renderer: gradient chrome.** `ChromeInstance` grew `bg2` — the SDF
      fragment now mixes `bg → bg2` vertically across the rect — and
      `DrawList::chrome_rect_gradient(rect, radius, thickness, bg, bg2, border)`
      is the normal chrome entry point (`chrome_rect` = flat special case).
      Instance stride 6×vec4; fallback (rotated transforms) composites
      `rounded_rect` + `vertical_gradient`. *(2026-09-26: that fallback is
      gone — it painted a square gradient over the rounded fill and had no
      AA. Rotated/scaled `chrome_rect(_gradient)`, `rounded_rect`,
      `rect_outline` and `rounded_rect_outline` are now one SDF instance; the
      chrome vertex shader reads the affine row-major like `Affine2` (it was
      transposed, so rotations turned the wrong way) and pads the quad by 2px
      when rotated/scaled so the AA ramp outside the edge is drawn.)*
- [x] **New material tokens on `Theme`/`StyleKey`** (all resolver/overlay
      addressable, round-trip tested): `plinth`, `travel` (scalar),
      `face_top/_hover/_pressed`, `face_bottom/…`, `edge_highlight(+hover/
      _pressed)`, `inner_shadow`, `edge_shadow`, accent/danger face gradient
      tops+bottoms per state, `on_accent`, `on_danger`. Existing keys retuned:
      near-black neutrals (#10171c backdrop, #16191d panels), compact sizing
      (13px text, 24px controls, radius 1, padding 4), teal oklch(200°) accent
      reserved for state, redesigned severity hues, sunken wells
      (`input_background` @ 42% black), doc-tab colors.
- [x] **`src/widgets/material.rs` — the face-over-plinth vocabulary.** `Tone`
      (Default/Accent/Danger/Ghost/Sunken) × `Material` state; `draw` paints
      plinth + gradient face + 1px top highlight (pressed: face drops `travel`
      px and a short inner shadow replaces the highlight), returning the face
      rect for label centering. `draw_well(_simple)` paints the sunken input
      field (inset shadow + under-line + accent border when focused).
      `sheen_over` composites the translucent face tokens over the state base
      (`Button`/`ButtonHover`/`ButtonPressed`) so `StyleKey::Button` overlays
      still recolor buttons — the seam tests carry over unchanged in spirit.
- [x] **Existing widgets restyled through the material:** Button (+ new
      `.tone(Tone)` builder; press is geometric, label rides the face),
      ImageButton, Checkbox (accent face + on-accent tick when checked, sunken
      trough when not), RadioGroup (accent disc + dark dot selected), Slider
      (sunken track, accent-gradient fill, light rectangular key knob),
      TextInput/NumberInput (via the well), Dropdown (trigger = well; open
      list = raised sheet), Tabs & menu sheets (held-key active tab, translucent
      accent row highlight), ScrollView bars (docked plinth track + material
      thumb), ProgressBar (sunken track + gradient fill + highlight).
- [x] **Fonts:** `bundled-font` now embeds the design's IBM Plex Sans regular,
      bold, italic, and bold-italic faces as deterministic default sans-serif,
      plus the matching IBM Plex Mono family for technical UI via
      `bundled_mono_font(&font_system)`. Both unmodified font families and their
      OFL-1.1 license notice are vendored under `assets/fonts/ibm-plex/`.

### New widgets from the design sheets

All under `src/widgets/`, exported from the crate root, unit-tested headless,
and rendered in new `4a:*` gallery sections.

- [x] **Toggle** (`toggle.rs`) — 28×15 slide switch; accent face when on, sunken
      trough when off; `.focusable()` Space/Enter.
- [x] **Badge / keycap / chip** (`badge.rs`) — `Badge` (see below), `keycap`
      (raised key cap with side line), `chip` (toggleable filter pill: raised
      at rest, held-in accent when on).
      *Badge is now one widget:* the old `badge` (free RGBA tint),
      `badge_toned` (Forge tones) and `hue_chip` (any hue, small) merged into
      `Badge::new(tone)` with `BadgeTone::{Draft, Baked, Stale, Error, Live,
      Hue(deg)}`, `.compact()` (13px, case kept, no edge — was `hue_chip`),
      `.on_accent(bool)` (flat plate on a selected row), `.width()`,
      `.draw(x, y)` and `.draw_right(right, y)`. `UiContext::badge_label`
      takes a `Badge`. The free-tint RGBA badge is gone.
- [x] **Breadcrumb** (`breadcrumb.rs`) — clickable path trail; final segment is
      the non-clickable current location.
- [x] **Pager** (`breadcrumb.rs`) — `◀ n / total ▶` strip with clamping arrows,
      or `.numeric()` page keys for small totals.
- [x] **Status bar** (`status_bar.rs`) — 26px strip; first cell stretches,
      hairline dividers between cells, `StatusCell::text/spacer/highlight`.
- [x] **Splitter** (`splitter.rs`) — 6px milled pane groove with centered 2×26px
      grip (idle/hover/captured accent-glow states), vertical/horizontal through
      `DragCapture`; reports `drag_delta` along the axis while owned. `AppShell`
      recomputes dock size from the captured pointer position so clamps do not drift.
- [x] **Tag input** (`tag_input.rs`) — well with removable chips + inline draft
      field; Enter commits, ✕ reports removal; all state caller-owned.
- [x] **Combo box** (`combo_box.rs`) — `draw_combo_trigger` (well + chevron key,
      editable query, Enter submits) + `draw_combo_list` (raised option sheet
      with accent match-highlighting), for popup-layer composition like
      `Dropdown`.
- [x] **Vector field** (`vector_field.rs`) — labeled XYZ rows; colored axis-tag
      scrubbing through one shared `DragCapture`; reports `(row, component,
      value)` deltas.
- [x] **Document tabs** (`doc_tabs.rs`) — editor tabs: active flush, inactive
      dropped 2px, dirty dot swaps to a ✕ key on hover.
- [x] **Asset grid** (`asset_grid.rs`) — thumbnail plate grid; selection =
      accent wash + inset ring; click reports the index.
- [x] **Busy states** (`busy.rs`) — `skeleton` (shimmer band, app-owned phase),
      `spinner` (accent arc on a ring), `dots` (pulsing trio),
      `empty_state` (glyph/title/body block returning its extent for a CTA).
- [x] **Gradient ramp** (`gradient_ramp.rs`) — 64-sample interpolated bar with
      draggable diamond stops (order-agnostic; `sample()` + `RampOutput`
      insert/drag reporting are pure).
- [x] **Curve editor** (`curve_editor.rs`) — sunken plot, 4×4 grid, filled
      curve region, draggable keys with neighbor-clamped x, empty-click insert.
- [x] **Popover** (`popover.rs`) — anchored arrow sheet; `place_popover` keeps
      the body inside bounds; `Popover::draw` reports close (✕ or outside
      click).

### Not ported (by design)

- Fantasy Theme sheet (explicitly out of scope).
- Backdrop-blur sheets: the popover/menu *looks* work today; the blurred-glass
  material itself is already available to apps via `UiRenderer::blur_backdrop`
  (render-side, not a widget concern).
- Palette 255-swatch panel: needs a texture/UV story for swatch cells that
  doesn't fit any existing widget; deferred until the editor needs it.

## 2026-09-15 (later) — shadow audit: curve-fill fix, deeper inset shadows, drop shadows

Bart asked whether the inner/outer shadows were missing and noticed the curve
editor's under-curve region was blank. Audit against the 4a design sheets found
three gaps, all closed:

- **Curve fill was triangulated wrong** (`curve_editor.rs`): the old two
  triangles per segment painted slivers beside the chord instead of the area
  under it. Now each segment emits the under-chord trapezoid
  (`a, b, b↓, a↓` split on the `b → a↓` diagonal) via the new
  `DrawList::triangle_gradient`, with the design's vertical accent fade
  (alpha 0.30 at the curve → 0.05 at the bottom). Key handles cast the
  design's `0 1px 3px` mini shadow.
- **Inset shadows were 2px stubs**; the design specifies `inset 0 2px 4px`.
  New `Theme::inner_shadow_depth` scalar (`StyleKey::InnerShadowDepth`,
  default 6) + shared `material::draw_inset_shadow(list, style, rect, depth,
  inset)` helper now used by wells, slider track, progress track, checkbox
  well, toggle off-state, chips, and the curve/ramp wells.
- **Outer drop shadows were entirely absent.** New `DrawList::drop_shadow(
  rect, offset_y, blur, radius, color)` primitive (five butt-joined gradient
  rects; SDF-instanced under translation) applied at half-CSS-blur falloffs
  from the design: tooltip `0 6px 18px`, dropdown list `0 10px 26px`,
  toast `0 12px 30px`, popover `0 14px 44px`.

Supporting changes: `DrawList::triangle_gradient` (per-corner colors),
`Vertex` now derives `PartialEq` (tests), the debug linter no longer flags
zero-alpha gradient skirts (`bg2` counts as paint) and exempts `Layer` nodes
from `overflows_declared` (a layer's rect is input-blocking bounds, not a
paint contract — popovers cast shadows past it by design). Gallery render
eyeballed: curve fill, floating sheets, and well depth all match the 4a
sheets; only the 5 pre-existing intentional `sibling_overlap` demo warnings
remain.

## 2026-09-16 — Toolbar, dock panels, and application shell

Design: `UI System Default Look/` mockups (4a Level Editor, 4a Menu Bar sheets).
Plan: `docs/design/menubar.md` covers the menubar; the toolbar/dock/shell are
new systems designed to compose with it and the existing widgets.

### New widgets

- [x] **Toolbar** (`src/widgets/toolbar.rs`) — edge-dockable strip of tool
      buttons with compact ridged grip, group separators, active-tool accent
      highlighting, a flush edge-attached gradient rail, and a trailing overflow
      key. `Toolbar::new(items).draw_with_id(id, rect, &mut state, &mut capture,
      grip_id, &mut ctx) -> ToolbarOutput`; default `draw` uses id 0. Tool
      buttons use plinth+face material (raised neutral idle, accent active).
      The grip opens a deferred popup dock chooser (Top/Right/Bottom/Left); the
      overflow key exposes items that do not fit instead of silently truncating.
      Drive `ToolbarState::begin_frame` → `push_open_layer` → base draw →
      `draw_open_layer` → `end_frame` around `LayerStack`; popup actions return
      `ToolbarEvent` and application selection/toggles remain caller-owned.
      Icons use `Icon` (PhosphorIcon or custom font). State is caller-owned
      `ToolbarState { edge, active_tool, active_toggles, .. }`. Headless tests cover interaction,
      orientation-aware geometry, overflow, popup selection, key materials, and
      the grip's translucent-white ridges/black counter-edge.
      API: `ToolbarId`, `ToolbarEdge` (`Left`/`Right`/`Top`/`Bottom`), `ToolDef`,
      `ToolbarItem` (`Tool`/`Toggle`/`Separator`), `ToolbarEvent`, `ToolbarState`,
      `Toolbar`, `ToolbarOutput`.
- [x] **Toolbar key tooltips** (2026-09-25). Before this, the toolbar only
      reported `ToolbarOutput::hovered` and nothing ever drew a tooltip. Now the
      base draw records the hovered key, and `ToolbarState::draw_open_layer`
      paints its tooltip on a tooltip layer above the sheet. It shows the label
      and the shortcut (mono, `Ink::TipHint`), 7px off the strip's outward
      side, with no delay and no fade (Forge `03-toolbar.html`). It is hidden
      while a sheet is open or any `DragCapture` drag is in flight, and it still
      shows on disabled keys. The painter is the reusable
      `TooltipHint::new(label).shortcut(s).side(TooltipSide::…)` with
      `.draw` / `.draw_into_layers` / `.layout`: anchored, flips to the opposite
      side when only that side fits, and is clamped into the viewport. Gallery
      row: "Toolbar — tooltip on hover".

- [x] **Dock panel** (`src/widgets/dock_panel.rs`) — tabbed, closable panel
      chrome for left/right/bottom docks. `DockPanel::new(side, tabs).closable()
      .draw(rect, &mut state, &mut ctx) -> DockPanelOutput`. Draws tab header
      (active = gradient bg + bright text, inactive = transparent + dim text) and
      panel background; returns the body rect for the caller to draw content into.
      Close button is a ghost-style `×`. The resize splitter is *not* internal —
      it's a layout concern drawn by `AppShell` or the caller. State is
      caller-owned `DockPanelState { visible, size, min_size, max_size,
      active_tab }`. 7 unit tests.
      API: `DockSide` (`Left`/`Right`/`Bottom`), `DockTab`, `DockPanelState`,
      `DockPanel`, `DockPanelOutput`.

- [x] **Application shell** (`src/widgets/app_shell.rs`) — layout composition
      that arranges menu bar + doc tabs + left/right/bottom docks with splitters +
      toolbar + viewport + status bar. `AppShell::new().with_menu_bar()
      .with_toolbar().layout(screen, docks, toolbar, &styles) -> ShellLayout`
      (pure geometry, no drawing). `draw_chrome(layout, docks, toolbar, &mut
      capture, &mut ctx) -> ShellChromeOutput` draws splitters, dock headers, and
      toolbar; applies splitter deltas with clamping. Well-known `DragId`
      constants (`SHELL_DRAG_LEFT_SPLITTER` etc.) at `0xA551_*`. 6 unit tests
      (all-zones-visible, hidden-dock-expands-viewport, no-overlap, toolbar-edge,
      heights, empty-shell).
      API: `AppShell`, `ShellLayout`, `ShellChromeOutput`, `SHELL_DRAG_*`.

### New `StyleKey` scalars

`ToolbarButtonSize` (24), `ToolbarPadding` (2), `DockTabHeight` (24),
`DockSplitterWidth` (6) — all with `Theme` fields, `get`/`set` arms, and
defaults. No new color keys (reuses existing palette: Panel, PanelBorder,
TabActive, TabInactive, Accent, Text, TextDim, etc.).

## 2026-09-16 — Menu-screen primitives (scrim, MenuList, arrow focus, tile fit)

From the "easy primitives for a main menu" request: thin composition over the
existing Button/Panel/Image/Anchor pieces rather than a monolithic menu
widget — a MenuScreen façade stays deferred until a real consumer wants one.

### New pieces

- [x] **Fullscreen scrim** (`draw_scrim` in `src/widgets/menu_screens.rs`) —
      one quad filled with the new `StyleKey::Scrim` color (theme default
      black @ 0.55), drawn between the game world/backdrop and the menu
      contents to push the scene back. Works on any layer; pair with
      `UiRenderer::blur_backdrop` for frosted glass. API:
      `draw_scrim(rect, &mut DrawList, &StyleResolver)`.
- [x] **MenuList** (`src/widgets/menu_screens.rs`) — a column of equal-width
      menu buttons, vertically centered as a block; row width derives from the
      widest label (≥3× label width, clamped to the rect). Caller owns
      `selected: &mut usize` (written in place, clamped); nav up/down wraps via
      `rem_euclid`, hover promotes the selection, and confirm activates it —
      but never on the same frame the selection moved, and never for a
      disabled row. Hover is resolved in a pre-pass before any row paints so
      every row's chrome reflects the same selection (a mid-loop mutation
      painted stale selection above the pointer for a frame). API:
      `MenuList::new(&[&str]).row_height(px).gap(px).enabled(&[bool])
      .focusable(base_id).draw(rect, selected, &mut DrawContext) ->
      MenuListOutput { activated: Option<usize>, hovered: Option<usize>,
      selected_changed: bool, intrinsic_width: f32 }`. 13 unit tests.
- [x] **Arrow focus nav** (`ArrowFocusNav` in `src/nav.rs`) — opt-in wrapper
      over any `NavMap` that turns the directional intents (arrows, d-pad,
      stick) into Tab-ring next/prev (up/left = prev, down/right = next) and
      consumes them, so a menu needs no extra wiring for gamepad/keyboard
      selection; `confirm`/`cancel` pass through. Off by default: sliders and
      text carets still own the arrows wherever the wrapper isn't applied.
      API: `ArrowFocusNav::over(inner_map)`. 4 unit tests.
- [x] **`ImageFit::Tile`** (`src/widgets/image.rs`, `DrawList::image_tiled`,
      shader wrap in `src/render/ui.wgsl`) — repeat an image at natural pixel
      size edge-to-edge across any box (tiled menu backdrop), partial tiles
      cropped at the right/bottom. Repetition is a fragment-shader
      region-relative `fract`, so a fullscreen backdrop costs **one** icon
      instance — no per-tile instance explosion. `IconInstance.flags` gained
      `[tile_wrap, tile_span_u, tile_span_v]` (the one-tile UV span, computed
      from the atlas region since `apply_crop_uv` already maps the full
      multi-tile span into atlas space). Requires a `SpriteId` source +
      `natural_size` (key sources fall back to Stretch); keep an opaque margin
      in the art for seamless tiling (atlas neighbors are never sampled, but
      the region's own halo edge is). 3 unit tests + `menu_gallery` eyeball.
- [x] **`tests/menu_gallery.rs`** — GPU render test (separate page, keeping
      `widget_gallery.rs` from growing) showing tiled backdrop, scrim +
      MenuList with pointer/selection, `Anchor::BottomRight` composition, and
      a centered title + menu column. Render with
      `DISPLAY=:0 cargo test --test menu_gallery -- --ignored --nocapture`.

### New `StyleKey` colors

`Scrim` — `Theme.scrim`, default `[0.0, 0.0, 0.0, 0.55]`, with `get`/`set`
arms and a `COLOR_KEYS` entry.

## 2026-09-16 — syntax-highlight fidelity: glyph byte mapping + dotted-capture resolution

Two bugs made Tree-sitter highlighting visibly wrong in multiline Lua (Bart:
"the highlighting seems to be mismatched to the text… not entirely random"):

- **Glyphs carried line-relative bytes.** cosmic-text's `LayoutGlyph.start` is
  relative to the glyph's *buffer line*, but the horizontal shaping branch of
  `build_vertices` used it raw, so `ShapedGlyph::byte_start` on every line after
  the first pointed back into earlier lines' bytes — style ranges resolved
  against the wrong text (line-1-shaped colors on every later line). Caret and
  selection looked correct because `text_caret_layout`/`text_visual_layout` and
  the vertical branch already rebased. `build_vertices` now adds the buffer
  line's start byte in both modes (direction prefix subtracted exactly once
  from the absolute byte). Regression: three GPU-gated `style_ranges_*` tests
  in `src/text.rs` (hard newlines, direction prefix, soft wrap) — the gap was
  that all prior `build_vertices` tests were `#[ignore]` and single-line.
- **Dotted captures resolved to the wrong category.** `configure` breaks
  equal-length matches by list order, so `keyword.function` matched both
  `keyword` and `function`; `function` being listed first stole the keyword.
  `CAPTURE_NAMES` is now ordered base-categories-before-their-dotted-modifiers
  (`keyword` < `function`, `variable` < `parameter`, …), pinned by
  `category_precedes_its_dotted_modifiers`. Also added `conditional`/`repeat`
  categories (defaulting to the keyword color) so Lua `if`/`then` and
  `while`/`for` keywords are no longer unstyled; the Lua test now asserts
  `function` (the keyword) colors as a keyword and `greet` as a function name.
  `examples/lua_highlight_probe.rs` (`--features syntax-lua`) renders a Lua
  snippet headless to `test_output/lua_highlight_probe.png` for eyeballing.

## 2026-09-16 — Settings form, bindings, and control mapping

"Define a bunch of settings and have that automatically transformed to a
settings configurator" — declarative form over caller-owned values, plus
control rebinding as just another field kind. Chosen by Bart: one spec with
bindings included, homogeneous values slice, and a pragmatic `Binding` enum
over what `InputState` already expresses (no input-layer changes).

### New pieces

- [x] **Declarative settings form** (`src/widgets/settings.rs`) — build a
      `SettingsSpec` (`section` / `toggle` / `slider` / `choice` / `binding` /
      `action`), keep a parallel `Vec<SettingValue>` the caller owns, and
      `SettingsForm::new(&spec).draw(&mut values, rect, &mut state, &mut ctx)`
      draws label-left/control-right rows and mutates values in place.
      `SettingsFormOutput { changed: Vec<usize>, activated, listening }`
      reports field indices. Sections draw as `Group` panels (or
      `.bare_headers()` title text); the label column auto-sizes to the widest
      label per section (`.label_fraction()` to pin); `intrinsic_height()`
      sizes a scroll viewport; every row joins the Tab focus ring. Choice rows
      open a `Dropdown` popup: drive `state.dropdowns.begin_frame` /
      `form.push_open_layer` / `layers.input_for_base` / ... /
      `form.draw_open_layer(...)` (applies the pick, returns the changed
      field) / `state.dropdowns.end_frame`. `default_values(&spec, &[(idx,
      value)])` builds the slice, dropping mistyped defaults so it can't
      desync. 13 unit tests.
      API: `SettingsSpec`, `SettingField`, `SettingValue` (+ `From`), `SettingsFormState`,
      `SettingsFormOutput`, `SettingsForm`, `default_values`.
- [x] **Bindings / control mapping** (`src/widgets/binding.rs`) — `Binding`
      enum: `Key(KeyCode)` for the named keys `InputState` carries as fields
      (Esc/Tab/Space/Enter/Bksp/arrows/Home/End/Del), `Char { c, ctrl, shift,
      alt }` for typed characters + modifier chords, `MouseLeft/Middle/Right`,
      `Pad(PadButton)` over the `GamepadNav` fields. `label()` renders
      "Ctrl+Shift+S" / "←" / "Mouse2" / "D-Up"; `is_down(input, pad)` matches
      edges and held state. The form's `binding` row shows the current
      binding as a button; clicking arms it (`state.listening`), the arm
      frame is grace-protected from capturing itself, Escape cancels, and the
      next key/char/mouse/pad press (via `state.pad`, the same snapshot the
      host feeds `map_gamepad`) becomes the new value. Conflict resolution
      (unbind the row that had it) is caller policy on `out.changed`. 7 unit
      tests.
      API: `Binding`, `KeyCode`, `PadButton`.

### Gallery

`tests/menu_gallery.rs` grew a `SettingsForm` section (checked toggle, slider
at 0.7, Medium dropdown, Space binding, Reset action) — canvas 640×980.

## 2026-09-17 — Frame repaint deadlines (`UiFrameResult`)

"Return repaint requirements and deadlines from a UI frame" (P1). Event-driven
hosts (winit `ControlFlow::Wait`/`WaitUntil`, daemon UIs) previously had no way
to know when the UI next changes appearance — animation transitions, toast
fades, and tooltip delays only advanced if the host kept redrawing, so a
still host either spun or froze its animations. Now the frame itself reports
when it needs to run again.

### New pieces

- [x] **`UiFrameResult`** (`src/frame_result.rs`) —
      `{ needs_repaint: bool, next_deadline: Option<f32> }` in seconds from
      frame end. `UiState::end_frame` now **returns** it (was `()`), and
      `Frame::run`/`Frame::run_layers` return `(R, UiFrameResult)` (breaking:
      previously just `R`). Conservative contract: any pending deadline implies
      `needs_repaint`; `IDLE` (false/None) means the host may sleep until the
      next input event. Host recipe:
      `let (_, frame) = state.frame(...).dt(dt).run_layers(&mut layers, |ui| {...});`
      then `ControlFlow::WaitUntil(now + frame.next_deadline)` / `Wait`.
      API: `UiFrameResult` (+ `IDLE`, `merge`), `MAX_DT`.
- [x] **Aggregated sources.** All three library timing sources now report
      pending time: `AnimationState::pending_deadline()` (running-min of
      in-flight transition remainders, maintained in `animate_color`/
      `animate_scalar`'s existing paths — no extra iteration),
      `ToastStack::pending()` (earliest fade start or expiry; on-demand scan of
      the bounded actives vec), `TooltipLayer::pending()` (delay remainder
      while a hover is pending). Anything already due reports `needs_repaint`
      without a future deadline.
- [x] **Library ticks everything.** `UiState::begin_frame` now ticks anim,
      **toasts**, and **tooltips** with one sanitized `dt` (previously hosts
      ticked toasts/tooltips manually — remove those calls or the timers run
      2×). Tooltip regions must therefore be registered *before* `begin_frame`
      (its tick resolves the hover target); the tooltip's own docs already
      required registration before `tick`, which is now the library's job.
- [x] **`dt` sanitization.** `frame_result::sanitize_dt`: NaN/negative/±inf →
      `0.0` (a broken clock freezes rather than jumps), finite values clamped
      to `MAX_DT` = 0.1 s, so a backgrounded window resuming with a 5 s delta
      advances at most one normal step instead of teleporting animations and
      instantly expiring toasts.
- [x] **App-owned timers.** `UiState::request_repaint_after(seconds)` and the
      `UiContext::request_repaint_after` verb (no-op outside interactive mode)
      fold caret-blink / spinner-phase style app clocks into the same
      deadline. Registrations are per-frame; call every frame while the timer
      should keep the loop awake. The earliest source wins.
- [x] **`examples/event_driven_ui.rs`** — complete winit host using
      `AboutToWait` + `ControlFlow::WaitUntil(next_deadline)`: zero redraws
      when idle, wakes exactly at hover fades and a `request_repaint_after`-
      driven caret toggle.

### Breaking / migration notes

- `end_frame()` callers that ignored the result keep compiling (it's not
  `#[must_use]`); `Frame::run` callers need `(out, frame)` destructuring.
- Hosts that called `toasts.tick(dt)` / `tooltips.tick(dt, &input)` themselves
  must **stop** — `begin_frame` does it now (double-ticking ages toasts 2×).
- `UiFrameResult.changed` from the design doc became `needs_repaint` — same
  meaning, and `next_deadline == None` carries the "nothing scheduled" case.

7 new unit tests in `src/frame_result.rs` + `src/frame.rs` (sanitization,
merge/finish semantics, per-source deadlines, earliest-wins, per-frame
registration lifetime, resume clamp). 1071 lib tests green.

## 2026-09-24 — Found during Forge design-token audit

- [x] **P1 — Bug: menubar reloads IBM Plex Mono into fontdb every frame a menu
  is open.** `menubar/state.rs:664` calls `bundled_mono_font()`, which goes
  through `load_font_family` → `load_font_bytes` → `db.load_font_data(bytes.to_vec())`
  for all four Plex Mono faces (~700 KB) on *every call*. fontdb keeps growing
  (memory + face-lookup cost) for as long as a menu stays open. Needs a
  load-once/cached handle (e.g. registered in `shared_font_system`, like Sans).
  Fixed (2026-09-25): the theme has a `mono_font` (the bundled Plex Mono by
  default), which the menubar uses; `bundled_mono_font` only loads the faces
  into a font system that doesn't have them yet.
- [x] **P1 — Bug: hex text colours in menus render too bright (sRGB treated as
  linear).** `TextBlock::with_color(u8,u8,u8)` → `color_to_rgba` (`text.rs:1250`)
  divides by 255 and passes straight through `ui_msdf.wgsl` to an `*Srgb`
  target, so the u8 values are effectively *linear*. Theme-driven callers
  (button, status bar) pass `linear * 255` and look right; but the literal
  sRGB hexes in `menubar/mod.rs`, `menubar/paint.rs` and `context_menu.rs`
  (comments claim "8-bit sRGB") render 19–73 steps too bright — e.g. disabled
  `#5d656c` shows as `#a3a9ae`, ink-on-accent `#041418` as `#224f56`. Same
  mistake: `AXIS_TINTS` (vector_field.rs), slider knob, asset-grid plate,
  toolbar popup text. Also, `with_color`'s doc says sRGB while every theme
  caller feeds linear — the API contract itself needs deciding.
  **Closed:** every colour in the crate is now sRGB-encoded and blended in
  sRGB space like the browser (`crate::color` docs; `UiRenderer` draws
  directly into non-sRGB targets and through an offscreen layer + composite
  for `*Srgb`/float ones). Text takes the same `[f32; 4]` via
  `TextBlock::with_color_f32`; `with_color(u8…)` bytes are plain sRGB too.
  Hosts clear with `UiRenderer::clear_color(theme.background)`; blur
  backdrops declare `Backdrop::encoding`.
- [x] **P1 — Two accents on screen.** Menus, context menu, splitter grip/glow
  and the latched toolbar key hard-code `#79c6d8` & friends from
  the old `design_handoff_forge_chrome/opaque-colors.md` (now deleted), whose oklch→hex conversions
  are wrong (hue drifts to 211–221). Forge `--accent` is `#3ebfc6`, which
  `theme.accent` already has. Full per-token audit:
  `docs/design/forge-token-audit.md`.
  Closed: menus and the context menu read `StyleKey::Accent`; a highlighted
  sheet row is `MenuSheetChrome::paint_highlighted_row` (accent plate +
  translucent `row_highlight_insets`, the design's `--row-hover-inset`), an
  open menubar title a plain accent plate. New `Theme::accent_tick` /
  `StyleKey::AccentTick` (`--accent-tick`) for ticks and radio dots.
  Splitter grip/glow, the toolbar grip and latched key, and the status-bar
  latched inset use the `--accent-grip/-glow/-latch-*` tokens, spelled with
  `color::oklch` in `ChromeTheme::default`. Theme drifts fixed in the same
  pass: accent-key hover top, danger-key pressed, `warning` (`--warn-rule`),
  key-face hover and key-inset alphas, `text_highlight` (`--ink-max`),
  invalid-ring alpha, toggle knob gradient.

## 2026-09-25 — Sidebar pieces (Forge `components/sidebar`, for agent-ui)

- [x] **Tokens.** The ink ladder as `StyleKey::Ink(Ink::…)` (27 roles), plus
  `AccentMatch`, `RowZebra`, `RowHover`, `RowHeld`, `WellDeep`, `EdgeHard`,
  the type steps (`TextSize`: caption 9 / meta 10 / dense 10.5 / row 11 /
  menu 11.5), the tracking steps (`Tracking`, in em) and `ListRowHeight` (22).
  `Theme::mono_font` holds the mono family once. `StyleResolver` has
  `ink`, `text_size`, `sans_block`, `mono_block` and `caption_block`
  (upper-case, tracked). DockPanel's tab labels use `Ink::Max` / `Ink::Tab`.
- [x] **Bug: letter spacing was em, documented as pixels.** cosmic-text takes
  `Attrs::letter_spacing` in em; gameui passed its pixel value straight
  through, so `with_letter_spacing(2.0)` at 10 px added 20 px per glyph. The
  value is now divided by the font size where it reaches cosmic-text
  (`letter_spacing_em`). Test: `letter_spacing_is_in_pixels_at_any_font_size`.
- [x] **Icons.** `PhosphorIcon` gains MagnifyingGlass, ArrowsClockwise,
  House, Folder, FolderOpen, CaretRight, CaretDown, ChatCircle and the rest
  the sidebar uses; the gallery's icon row lists `PhosphorIcon::ALL`.
- [x] **IconKey** (`widgets/icon_key.rs`, `phosphor-icons`). A square key
  with one icon at the design's sizes (`TOOLBAR` 24, `STATUS` 18, `HEADER`
  17), any `Tone`, held and disabled; its rect is the face plus the plinth
  travel. `UiContext::icon_key(icon, size, tone)`; `icon_button` now draws an
  `IconKey` sized to its height. `Button::held` latches a key down without
  clicking it; an empty `Button` label draws no text.
- [x] **Bug: MSDF icons and glyphs drew stray ink.** Lines, dots and
  stair-steps of ink away from the outline: beside the house, palette and
  angle icons, running off the gear and the chat bubble, above Plex's `|`
  and `[`. Causes, all in how fdsm takes an outline as it comes: no error
  correction; corner ties between two edges decided by rounding noise (fdsm
  stores a line as start + offset); zero-length segments (NaN direction);
  Phosphor's hairpins (the outline runs a fraction of a pixel forward and
  straight back, which a distance field renders as an endless spike); and
  mixed contour winding. `glyph_msdf.rs` now snaps, drops degenerate
  segments, removes hairpins, orients contours and runs `correct_error_msdf`.
  Tests: `icon_fields_have_no_stray_ink_or_holes` and
  `text_fields_have_no_stray_ink_or_holes` render every icon and ASCII glyph
  at the sizes in use and compare against the true fill; each step has a
  focused test. `fdsm` builds at `opt-level = 3` in dev so they run in ~2 s.
- [x] **SearchField** (`widgets/search_field.rs`, `phosphor-icons`). A round
  well (`--radius-search`) with the magnifier, the caller's retained
  `TextInput` and, once there is text, a round ghost clear key. 28 px tall.
  `UiContext::search_field(id, &mut String, placeholder, w)`. To draw inside
  it, `TextInput` gained `well` (skip its own well) and `insets` (separate
  left/right text insets). `material::draw_well_rounded` paints a well of any
  radius with the design's box shadows (`--well-inset`,
  `--well-focus-ring`), so the ring and inner shadow follow the rounding.
  `text_input`, `password_input`, `text_area` and `search_field` share one
  retained-editor helper (`UiContext::retained_text_field`).
- [x] **Bug: `Button::with_travel` only moved the label.** The face dropped by
  the theme's travel regardless; `Material` now carries the travel. Test:
  `a_travel_override_moves_the_painted_face_too`. `IconKey` gained `travel`
  and `radius`.
- [x] **Bug: key highlights ignored the corner radius.** The 1 px top
  highlight was a straight quad and the press shadow a 2 px band, so round
  keys showed a flat line across their top. Both are now inset box shadows
  inside the face's border, like the design's `--key-inset*`; the press
  shadow is the design's soft `inset 0 2px 3px`. Test:
  `highlights_and_press_shadows_follow_the_face_rounding`.
- [x] **ListView** (`widgets/list_view.rs`, `phosphor-icons`). The design's
  list on top of `List`: 22 px rows (34 when two-line) with an optional
  Phosphor glyph, a sans or mono label with ellipsis, a mono sub line and a
  right-aligned mono meta on the label's baseline. The first case-insensitive
  `highlight` match is tinted `AccentMatch`, or underlined on an accent row.
  Disabled rows are dimmed and never selected; an empty list shows a
  magnifier and a message. Rows come from a per-index closure, so only the
  visible ones are built. The caller owns the selection (`selected` in,
  `ListViewOutput::select` / `open` out). `UiContext::list_view(view, id,
  count, selected, state, h, row)` registers a focus id and takes focus on a
  click, so the selection turns accent in the same frame.
- [x] **List follows the design's rows.** Zebra, hover and selection use the
  `RowZebra` / `RowHover` / `Accent` / `RowHeld` tokens with the design's
  edge lines; the selection is accent only while the list is `focused`.
  `List::disabled(pred)` rows don't hover, select or activate and the arrow
  keys step over them; a double-click activates; `ListItem` carries
  `focused` and `disabled`; `ListState::sync_selection` follows a
  caller-owned selection. The old `UiContext::list_view` verb (a raw `List`)
  is now `virtual_list`, since `list_view` draws a `ListView`.
- [x] **Bug: style-range underlines were ignored.** `TextStyleRange.underline`
  drew nothing; span underlines were measured in the default font rather
  than the block's, and ran past an ellipsis. `DrawList::text` now
  underlines both, in the block's family, cut where the text is cut
  (`text::ellipsis_cut`). Tests in `draw_list.rs`.
- [x] **Bug: List and Table culled with a stale scroll offset.** Both read
  `scroll.offset` before `ScrollView` eased it toward the target, so during
  a glide (a keyboard reveal, a wheel notch) or a jump they drew and
  hit-tested the rows for the previous position: blank strips and clicks on
  the wrong row. They now use `begin`/`end` and read the offset after
  `begin`. Tests: `rows_and_clicks_follow_the_offset_the_frame_draws_at` in
  both. The gallery's virtualized cell, which wrote `offset` directly and
  drew empty, uses `snap_to`.
- [x] **P3 — Pre-existing clippy warnings.** `cargo clippy --all-targets`
  reports ~60 warnings across 25 files (material.rs 11, the shadow/instancing
  tests, app_shell, menu_screens, …), none new. Either fix them and make
  clippy part of the checklist, or decide it isn't a gate.
  Fixed (2026-09-25): `cargo clippy --all-targets -- -D warnings` is clean
  with default features, `--no-default-features` and `--all-features`. The
  repeated caller-owned scroll-glide report in `UiContext` is one helper
  (`report_scroll_glide`), `MenuList` has `row_enabled`, and the
  `event_driven_ui` example returns the Quit click instead of taking an out
  parameter.
- [x] **Bug: GPU tests didn't build without `headless`.** Five test files use
  `HeadlessGpu` but didn't declare the feature, and the gallery's toolbar and
  app-shell cells weren't gated on `phosphor-icons`, so
  `cargo test --no-default-features` failed to compile. They now have
  `[[test]] required-features` and `cfg` gates. Nine lib tests that need
  real glyphs or Plex by name (ink bands, text measurement, underline
  fonts, the menu sheet's mono hint) failed without `bundled-font`; they
  are gated on it like the existing font tests.
- [x] **DockStack / DockSection** (`widgets/dock_stack.rs`,
  `phosphor-icons`). Collapsible sections stacked in a dock: a raised 22 px
  header (caret, mono-capitals title, count, ghost `IconKey` actions), an
  optional recessed toolbar strip, and a body the caller fills. Expanded
  sections share the height by weight above a minimum body (66 px), fixed
  sections take their height, collapsed ones their header; a 6 px splitter
  between expanded neighbours turns every weight into its current height
  when dragged, so the others hold still. `DockStack::layout` is a pure
  function; `DockStackState` is caller-owned. Chrome in
  `theme.chrome.dock_section` (`DockSectionChrome`).
- [x] **ScrollView overlay bars** (Forge `ScrollArea`). `ScrollView::overlay`
  floats a thin thumb over the content instead of docking a gutter beside
  it; the thumb takes the pointer and drags like a docked one. Thumb faces
  come from `theme.chrome.scrollbar` (`ScrollbarChrome`: idle, hovered,
  dragged). ListView uses overlay bars.
- [x] **Bug: docked step keys didn't scroll.** The step keys were drawn but
  had no input handling, so clicking them did nothing. They now press,
  hover and scroll by a step. Test: `docked_step_keys_scroll_by_a_step`.
- [x] **Bug: the thumb's length used the track as the visible amount.** The
  thumb was `track × track / content`, where the track is the viewport minus
  the step keys, so it came out shorter than the visible fraction. It is now
  `track × visible / content`. Test:
  `thumb_extent_proportional_to_visible_fraction`.
- [x] **`ListRow::sub` is now `subtitle`** (the design's name).
- [x] **Tree follows the design** (Forge `Tree`). 22 px rows
  (`ListRowHeight`, also in `UiContext::tree_row`), 11 px indent, a ▾/▸
  caret, an optional per-node glyph (`TreeNode::with_glyph`, a sprite or,
  with `phosphor-icons`, a `TreeIcon::Phosphor`; `TreeAction::phosphor`),
  labels at the menu size in `Ink::Title`. Selection is the list's accent
  bar with on-accent ink, and the held (grey) bar while a wired focus id
  isn't focused. `TreeNode::with_disabled`: a disabled node is dimmed, never
  hovered or selected, its actions still fire, a disabled branch still
  expands by pointer, and the arrow keys step over it. Selection painting
  is shared with `List` (`list::paint_selected_row`); `DrawList::
  x_centered_text_y` centres a line's x-height on a row (List, ListView and
  Tree use it). Tests in `tree.rs`; gallery cell "Tree — glyphs · selected ·
  disabled · hovered".
- [x] **Opening a tree row.** For rows with an action of their own (open the
  folder, show the asset): `TreeNodeOutput::opened` reports a double-click
  on the row body (not the caret, an action or a disabled row), and
  `TreeState::set_enter_opens(true)` makes Enter/Space report the selected
  row through `TreeState::opened()` instead of toggling it (branches then
  open and close with Right/Left and their caret). Off by default, so
  existing trees still toggle on Enter. Tests in `tree.rs`. agent-ui's Disk
  tab opens a folder as the project this way.
- [x] **Toasts follow Forge `feedback/Toast` and can wait to be dismissed.**
  A toast is a tone pip, a title (menu size, `Ink::Emph`) over a body (row
  size, `Ink::Glyph`, 1.45 leading), and a ghost × close key; without a
  title the message is the title. It no longer draws a `Banner`.
  `Toast::until_dismissed()` stays until closed (errors); `with_key` makes a
  push replace the shown toast with the same key instead of stacking a copy;
  `ToastStack::{dismiss(key), clear(), toasts()}`; `placed()` gives the
  shown toasts with their rects and `close_rect(rect)` a toast's close key,
  for hit tests and app-level tests. `pending()` ignores
  toasts without a time. The stack lays out in an `area` rect (e.g. below a
  menu bar) rather than the whole screen. `push_layer(layers, area, styles)`
  pushes a popup layer over the visible toasts so clicks on them don't reach
  the UI under them, and `draw(area, ctx) -> Option<Toast>` draws with a
  `DrawContext` (the close keys need input) and returns the dismissed toast.
  Breaking: `draw(w, h, list, style)` is gone, and `Toast` derives
  `PartialEq`. Tests in `toast.rs`; gallery cell "Toast stack (top-right)".
- [x] **Bug: frames with many text runs hung on Metal.** The ordered paint
  stream opened one render pass per run (every text run between two quads
  started a new pass). wgpu-core opens a Metal command buffer per pass and
  the queue allows 2048, so a frame of ~1,100 runs (the widget gallery)
  blocked forever in `Queue::submit`. The renderer now uploads every run
  first and draws the whole stream in one pass (`PreparedRun`,
  `TextRenderer::draw_prepared`, `render::load_pass`); pixels are identical.
  `RenderStats::color_passes` is now `render_passes` (all passes opened) and
  `UiRenderer::frame_stats` returns the last frame's stats. Test:
  `tests/render_passes.rs` (3,000 runs, one pass, order kept).
- [x] **EmptyState follows the design** (`widgets/empty_state.rs`, Forge
  `EmptyState`). A sunken box (`WellDeep` fill, `EdgeHard` border, the
  design's `inset 0 2px 5px` shadow) with a centred column 9 px apart: a
  20 px glyph in `Ink::Empty` (text, or a `PhosphorIcon` with
  `phosphor-icons`), an optional title (menu size, `Ink::Tab`), an optional
  hint (dense, 1.5 line height, `Ink::Caption`) and an optional accent
  action key. `EmptyState::new()…draw(rect, ctx) -> bool` replaces the free
  `empty_state` function and its separate CTA button;
  `UiContext::empty_state(&es, h)` replaces `empty_state_block` and puts the
  action in the Tab ring. `TextBlock::with_line_height` sets a line box;
  `color::text_color` is the one `[f32; 4]` → text colour conversion (the
  Tree and ListView tests had their own copies).
- [x] **cosmic-text 0.19, and one shaping cache for measuring and drawing.**
  cosmic-text 0.14 → 0.19 (it caches HarfRust shape plans, which alone took
  agent-ui's scrollbar drag from 70.7 to 17.3 ms a frame;
  `Buffer::set_size`/`set_wrap`/`set_text` no longer take the `FontSystem`,
  and `FontSystem::get_font` takes the glyph's weight). The measurer and the
  renderer used to shape every text twice, each with its own cache; they
  now share `SharedFontSystem` (`src/shaping.rs`), which holds the
  `FontSystem`, the shaped layouts and the vertical metrics.
  `FontSystemHandle` is `Arc<Mutex<SharedFontSystem>>` (breaking: callers
  lock it and call `font_system()`). A block is laid out once per
  `LayoutSpec` and content; the measurer's height for a block is the height
  of the layout the renderer draws, including its own line height (it
  measured at the default 1.25 before, so a block with another line height
  was sized wrongly — a toast's body now clears its bottom edge). The drag
  through the 2,438-event transcript is now 12.9 ms a frame (worst
  157 → 26 ms). Tests in `shaping.rs` and `text.rs`
  (`a_block_measured_for_layout_is_drawn_without_shaping_it_again`,
  `measuring_text_and_measuring_its_block_share_one_layout`,
  `a_block_is_measured_at_its_own_line_height`).
  `SharedFontSystem::set_layout_budget` changes the layout budget (lowering
  it trims at once). agent-ui's background row-height thread measures with
  its own font system at budget 0, which keeps only the last layout, since
  it only wants heights (`with_no_layout_budget_only_the_last_layout_is_kept`).

## 2026-09-26 — Missing Forge components, batch A (small pieces)

Built from the Forge Design System's `components/*` sources. Coverage
61 of 77 (was 54).

- [x] **CountBubble** (`data`) — `CountBubble::new(n).draw(list, s, x, y)
  -> Rect`, `width()`, `COUNT_BUBBLE_HEIGHT`. Raised danger pill.
- [x] **StatusIcon** (`feedback`) — `StatusIcon::new(Severity).size(..)
  .glyph(..).draw(list, s, x, y) -> Rect`; `STATUS_ICON_SIZE` (22),
  `STATUS_ICON_INLINE_SIZE` (14); `tone_glyph` / `tone_ink`.
- [x] **Placeholder** (`feedback`) — `Placeholder::image()` (hatched,
  crossed, dashed; `.round(true)`; `.label("")` hides the chip) and
  `Placeholder::text(lines)` with `.height()`. Draws only what fits.
- [x] **DropZone** (`data`) — `DropZone::new(label).active(bool)
  .draw(rect, list, s)`; `DROP_ZONE_SIZE`. The caller decides "over".
- [x] **FieldLabel** (`forms`) — `FieldLabel::new(text).value(..)
  .draw(list, s, x, y, width) -> Rect`, `FieldLabel::height()`.
- [x] **Panel** (`layout`) — reworked to Forge: `Panel::new().title(..)
  .aside(..).padding(..).gap(..).draw(rect, list, s) -> content Rect`,
  `content_rect()`; `PANEL_RADIUS` / `PANEL_PADDING` / `PANEL_GAP`. The old
  `Panel { x, y, width, height }`, `Panel::centered` and `Panel::draw_at`
  are gone (`Group` and `UiContext::panel` use the new one).
- [x] **DockSection** (`sidebar`) — already built in `dock_stack.rs`; now
  has its own gallery section.
- `DrawList::dashed_rect_outline` and `DrawList::hatch` are shared now
  (Thumb's slot used private copies). `hatch` cuts its lines to the rect
  instead of relying on a clip.
- The Forge hues (`HUE_ACCENT` …) moved from `badge.rs` to `color.rs`.
- [x] **Status dot in any hue** (`feedback`) — `Status::Hue(deg)`, like
  `BadgeTone::Hue`: `oklch(0.78, 0.12, deg)` with a glow in the same colour,
  for a state Running / Waiting / Unread don't name. `Status` is no longer
  `Eq` or `Hash` (it holds an `f32` now).

## 2026-09-26 — Missing Forge components, batch B (dialogs)

Built from the Forge Design System's `components/*` sources. Coverage
66 of 77 (was 61).

- [x] **Sheet** (`layout`) — `Sheet::new().title(..).description(..)
  .tone(Severity).meta(..).actions(&[SheetAction]).content(h).body(h)
  .lead(w).width(w).focusable(base)`, then `draw(rect, ctx)` or
  `draw_with(rect, ctx, |slot, rect, ctx| ..)` → `SheetOutput { rect,
  content, body, lead, clicked }`. `height()`, `place(bounds, SheetAlign,
  ..)`, `content_width()`. `SheetAction::new(label).tone(..).enabled(..)
  .leading(true).space_after(px)`. Slots are filled before the keys, so
  the Tab ring follows reading order. Chrome: `ChromeTheme::sheet`
  (`SheetChrome`: surface, 4 shadows, footer, footer rule, backdrop),
  overridable through `StyleOverlay::set_sheet`. `SHEET_WIDTH`,
  `SHEET_BLUR`.
- [x] **Modal** (`layout`) — `ModalState` (`open()`, `begin_frame(&mut
  input)` claims Escape, `close(&mut focus)` gives focus back) and
  `Modal::new()` (the Sheet builder plus `autofocus(..)`,
  `dismiss_on_backdrop(..)`); `draw(bounds, state, ctx) -> ModalOutput {
  sheet, dismissed }`. Draws the backdrop over `bounds` and nothing outside
  it. `MODAL_WIDTH`, `MODAL_BACKDROP_BLUR`.
- [x] **AlertDialog** (`dialogs`) — `AlertDialog::new(title).message(..)
  .detail(..).tone(..).ok_label(..).width(..).draw(id, bounds, &mut
  AlertDialogState, ctx) -> bool`. The mono detail block scrolls past
  96 px. `ALERT_DIALOG_WIDTH`.
- [x] **ConfirmDialog** (`dialogs`) — `.message .tone .confirm_label
  .cancel_label .alt_label .dont_ask_label .destructive .width`, `draw(id,
  bounds, &mut ConfirmDialogState, ctx) -> Option<ConfirmOutcome { choice:
  ConfirmChoice, dont_ask }>`. Destructive: danger key, focus on Cancel.
  `CONFIRM_DIALOG_WIDTH`.
- [x] **PromptDialog** (`dialogs`) — `.description .label .hint
  .placeholder .validate(&dyn Fn(&str) -> Option<String>) .required
  .ok_label .cancel_label .width`, `draw(id, bounds, &mut
  PromptDialogState, ctx) -> Option<PromptOutcome>` (`Submit(String)` /
  `Cancel`). The error shows after the first edit; Enter submits.
  `PROMPT_DIALOG_WIDTH`.
- `TextInput::with_invalid(bool)` (error border), `TextInput::select_all`
  is public, and a field inside a layer now joins that layer's Tab ring
  (it registered with the base ring before, so Tab could never reach a
  field in a modal).
- `DrawContext::with_layer(layer)`.
- `BoxShadow::ink_rect(element)`: the area a shadow paints. Sheet and
  Toast declare it in their debug scope.
- **Fixed:** a quad rounded on one side only (square top, rounded bottom)
  showed a dark seam across its middle row: the inner-edge distance in
  `ui.wgsl` bottomed out at `-radius` inside a rounded quadrant, and
  `fwidth` read the jump as an edge. Regression test in
  `tests/chrome_instancing.rs`.
- `UiRenderer::set_view_origin(x, y)` / `view_origin()`: render a window
  of a larger canvas (text, clips and `blur_backdrop` follow).
  `tests/view_origin.rs`.
- The gallery renders in pages of at most 4096 rows (`PAGE_MAX`), split
  between sections, instead of one canvas-sized texture, which had hit the
  16384 px limit. It no longer asks the adapter for raised limits.

## 2026-09-26 — Missing Forge components, batch C (DragList)

Coverage 67 of 77.

- [x] **DragList** (`data`) — `DragList::new(&[DragItem])`,
  `DragList::height(rows, &styles)`, `draw(id: DragId, rect, &mut
  DragListState, &mut DragCapture, ctx) -> DragListOutput { moved:
  Option<DragMove>, dragging }`. `DragItem::new(label)`, plus
  `.icon(PhosphorIcon)` with `phosphor-icons` (the default glyph is a
  half-filled square drawn with shapes). `DragMove { from, to }::apply(&mut
  [T])` reorders the caller's data. `DragListState::dragging()` / `slot()`.
  The ghost goes on top: `draw_ghost_layer(&mut LayerStack, ..)` (a tooltip
  layer, never takes input) or `draw_ghost(&mut DrawList, ..)`. A press
  that never moves reorders nothing. `DRAG_ROW_HEIGHT`. Rows past the
  well's bottom aren't drawn, so a long list costs only its visible rows
  (bench `drag_list` in `ui_stress`: ~4 µs a frame at 1,000 and at 100,000
  items).
- `material::draw_deep_well` / `deep_well_ink` (crate-internal): the tall
  sunken well shared by DragList and AlertDialog's detail block.
- `DrawList::dot_grid(origin, (cols, rows), dot, pitch, color) -> Rect`,
  shared by the DragHandle and DragList grips.
- **Fixed:** the debug report flagged a layer (popup, tooltip, modal) as
  `sibling_overlap` with the base content under it. A layer is stacked
  above the base on purpose; layer roots are no longer compared with
  their neighbours. The gallery drops 13 false warnings (101 problems).
- **Fixed:** `--no-default-features --all-targets` didn't build:
  `tests/view_origin.rs` lacked `required-features = ["headless"]`, and a
  `ui_context` test used `Tone`, whose import is behind `phosphor-icons`.
  The `sheen_over` re-export warned as unused without `phosphor-icons`.

## 2026-09-27 — Missing Forge components, batch D (inspector)

Coverage 71 of 77.

- [x] **PropertyRow** (`inspector`) — `PropertyRow::new(label)` with
  `.step(f64)`, `.precision(usize)`, `.unit(&str)`, `.mixed(bool)`,
  `.read_only()`, `.label_width(f32)`; `draw(id: DragId, rect, value: f64,
  &mut PropertyScrub, &mut DragCapture, ctx) -> PropertyRowOutput { value,
  changed, scrubbing }`. As in Forge there is no typing: drag the label to
  scrub (`step` per px, the label lights up), or step with ▴▾. One
  `PropertyScrub` serves a whole panel. `draw_slot(rect, ctx) -> Rect`
  draws only the label and hands back the value column, for a row holding
  some other control (a Slider, a Checkbox). `PROPERTY_ROW_HEIGHT`,
  `PROPERTY_LABEL_WIDTH`.
- [x] **PropertyGroup** — `PropertyGroup::new(title).summary(&str)`;
  `draw(header, &mut open, ctx) -> bool` for the header alone, or
  `draw_in(&mut PropertyStack, &mut open, ctx, |rows, ctx| ..)` to take the
  header from a stack and lay the rows under it while open.
  `PropertyStack::new(x, y, width, gap)` hands out full-width rects:
  `take(h)`, `row()`, `bottom()`. `PROPERTY_GROUP_HEADER_HEIGHT`,
  `PROPERTY_ROW_GAP`.
- [x] **FileField** — `FileField::new(label).file(Option<FileRef { name,
  meta }>)`, `.mixed(bool)`, `.mixed_count(usize)`, `.accept(&str)`,
  `.label_width(f32)`, `.focusable(base)`; `FileField::height(list,
  &styles)`; `draw(rect, ctx) -> FileFieldOutput { browse, clear }`. An
  empty well browses when clicked.
- [x] **Inspector** — `Inspector::new(InspectorSelection::{None, Single {
  name, path }, Multi { count }})` with `.tab(&str)`, `.dirty(bool)`,
  `.max_body_height(f32)`, `.empty_text(title, hint)`, `.focusable(base)`
  (pin, close, Apply, Revert, Delete = base..base + 4);
  `height(width, &InspectorState, list, &styles)`; `draw_with(rect, &mut
  InspectorState, ctx, |body: &mut PropertyStack, ctx| ..) ->
  InspectorOutput { body, pin, close, apply, revert, delete }`. The body is
  measured while drawn (`InspectorState::content_height()`), so `height`
  and the scroll limit run a frame behind. Apply and Revert need `dirty`;
  Delete needs a selection. `INSPECTOR_WIDTH`, `INSPECTOR_MAX_BODY_HEIGHT`.
  Theme: `InspectorChrome` (`theme.chrome.inspector`,
  `StyleOverlay::set_inspector`), `StyleKey::AccentGrip` /
  `StyleKey::AccentGlyph`. Bench: `inspector` in `ui_stress` (0.11 ms at
  100 rows, linear).
- `DrawContext::reborrow_with_input(&input)`: the same context reading
  another input. `ScrollView` moves drawing by the scroll offset but not
  the pointer; the Inspector hands its body the pointer in content space
  this way, so its rows hit-test where they are drawn.
- `IconKey` no longer needs `phosphor-icons`: `IconKey::glyph` works
  everywhere, only `IconKey::new(PhosphorIcon)` is gated.
- `material::draw_row_well` / `row_well_ink` (crate-internal): the 23 px
  row well (`--well`, `--well-inset-row`, the accent ring when active)
  shared by PropertyRow, FileField and the Inspector's name.
- **Fixed** (found in the gallery): a PropertyGroup summary could show "…"
  instead of "3". Its box was `right - (right - w)` wide, which float
  rounding can leave a hair under `w`, and the renderer cuts any text wider
  than its box. The summary now right-aligns in all the room right of the
  chevron.

## 2026-10-03 — Charts for agent-ui's usage history (Forge `components/data`)

Built from Forge's `BarChart.{jsx,prompt.md}` and `MiniMeter`. Coverage 74
of 80.

- [x] **BarChart** (`data`) — `BarChart::new(&[Bar], &[BarSeries], &format)`
  with `.height(..)` (`BAR_CHART_HEIGHT`, 190), `.max_bar_width(..)`,
  `.hovered(Option<usize>)` (lit from outside, e.g. a table row),
  `.hovered_series(..)`, `.legend(bool)`, `.reference_label(..)`,
  `.empty_labels(empty, zero)`; `measure_height(width, list, s)`;
  `draw(x, y, width, list, s, input) -> BarChartOutput { hovered,
  hovered_series, height, tooltip }`; `draw_tooltip(&BarTooltip, viewport,
  list, s) -> Option<Rect>`, drawn by the caller on a layer above. A `Bar`
  stacks `segments` (one per series) bottom up on whole pixels, with an
  optional dashed `reference` and a hatched `current` mark. The axis tops
  out at `nice_max` in thirds; a lone bar over 3× the next is broken and
  labelled "▲ value". `BarSeries::estimated` paints 40% inside a full
  outline and adds "EST." to the legend. Hover dims the other bars to 45%,
  a hovered legend entry fades the other series to 25%.
- [x] **MiniMeter** (`data`) — `mini_meter(list, s, x, center_y, value,
  warn_at) -> right edge`: a 30×5 well and its percentage, amber from
  `warn_at` (`MINI_METER_WARN`, 0.8). `MINI_METER_WIDTH`.

## 2026-10-08 — Disabled widgets

- [x] **A disabled widget took clicks, or let them through.** Found from
  agent-ui, where `enabled_scope(false, …)` greyed a `text_button` that still
  reported clicks once the retained interaction scene resolved it (from the
  second frame), while a key disabled by its own flag dropped out of hit
  testing, so the click landed on whatever was under it. Now
  `DrawContext::enabled` (`with_enabled`, set by every `UiContext` verb from
  its enabled scope) registers hit regions disabled; `InteractionScene` keeps
  disabled regions in hit testing as blockers with idle responses, never
  captures one, and stops talking to a held region once it is disabled.
  `DrawContext::register_focus` skips a disabled context, a disabled
  `Pressable` stays out of the Tab ring, and so do `UiContext`'s tree and
  list views inside a disabled scope.

## 2026-10-08 — Edge anti-aliasing and chart drawing cost

- [x] **A whole-pixel quad's edge pixels painted at 84%.** `shade_chrome`
  ramped its edges with `1 - smoothstep(-aa, aa, d)`, two pixels wide, so a
  white 1 px `quad` read 237, and it took `aa` from `fwidth` of the distance,
  which collapses where the field folds (flat across a box corner's 2x2 block
  and along a thin rule's centre line), so corners and fractional thin rules
  came out hard. Chrome, stripes and circles now use a one-pixel ramp centred
  on the edge (`edge_coverage`), sized from the distance's gradient
  (`box_sdf`, `chrome_rounded_rect_sdf`, `inner_sdf`) and the pixel pulled
  back to local space; translate-only chrome and stripe quads pad 1px so a
  fractional edge keeps its outside pixel. Text underlines snap to whole
  pixels when untransformed. Regression:
  `tests/chrome_instancing.rs::whole_pixel_quads_are_solid_to_their_edges_and_fractional_edges_split`.
  `tests/multi_pass_render.rs` had only passed through a quad's old 16% bleed
  (it looked for cyan text in the red channel); it checks every channel now.
- [x] **Charts drew one shape per hatch line and per bar.** `DrawList::stripes`
  (`Stripes`, `Stripes::hatch`, `crisp`) draws hatching and dashes as one
  analytic record (`hatch`, `dashed_hline`, `dashed_rect_outline`);
  `BarChart` groups bars past one per 2px and draws narrow bars on whole
  pixels without a top edge. Benchmarks: `charts_build`, `charts_render`;
  shader checks: `tests/stripes.rs`.

## 2026-10-08 — Layers in the hit scene and the Tab ring

- [x] **P2 — `UiContext::modal_begin` doesn't scope focus to its layer**, and
  the wider bug under it: a widget behind a modal still took clicks outside
  the modal's panel (from the second frame, when the retained interaction
  scene decides), because the scene knew nothing of layers — every
  `UiContext` widget registered on layer 0 and nothing stood for the
  backdrop. Now `UiState::block_under_layer(layers, index)` registers the
  layer's blocker (`InteractionScene::block`: a disabled region at sequence
  0 of the layer, everywhere for a modal, over the rect for a popup, none
  for a tooltip) and records the top modal, whose ring `end_frame` keeps Tab
  in (`FocusState::end_frame(Some(modal))` no longer falls back to the base
  ring when the modal has nothing to focus; with no modal, Tab reaches the
  layers' rings after the base's). `UiContext::interactive_layer(layers,
  index, …)` draws into a host-pushed layer and blocks it;
  `UiContext::on_layer(index)` marks a context built over a layer's own
  list; `modal_begin`/`popup_begin` and `UiState::push_dropdown_layer` block
  their layers. Every `UiContext` widget gets its layer as
  `DrawContext::active_layer` (`with_active_layer`), and its tree and list
  views join that layer's ring (`FocusState::register_in`).

## 2026-10-08 — Anti-aliased strokes (SDF lines, `docs/design/sdf-lines.md`)

- [x] **Lines were hard-edged soup quads, with no joins, caps or dashes.**
  `line` now records one analytic segment (kind 3 in the analytic stream,
  full affine, clip), and `stroke_line`, `stroke_polyline` and
  `stroke_closed` take a `Stroke` (`Cap`, `Join`, miter limit, `Dash` with
  an offset). Corners paint each pixel once, so translucent strokes no
  longer darken where segments meet; whole-pixel axis-aligned strokes snap
  to the pixels the soup quad covered. `polyline` is removed; the spinner,
  checkbox and menubar ticks, chevrons, curve editor and the placeholder's
  dashed circle use the new calls. Shader checks: `tests/strokes.rs`;
  Chromium comparisons: `tests/stroke_browser_parity.rs` with
  `fixtures/browser/sdf-lines/`; benchmarks `strokes_build`,
  `strokes_render`.

## 2026-10-09 — Text contrast (from the gpui comparison)

- [x] **P2 — Stem darkening / coverage gamma.** Light text on a dark
  background looked thinner than dark text on a light one, because edges
  blend in sRGB space. `ui_msdf.wgsl` now corrects crisp edge coverage for
  the text's colour with DirectWrite's enhanced contrast and gamma ratios,
  as Windows Terminal and gpui do (`render/text_contrast.rs`: `TextContrast`,
  the ratio table, and a CPU twin of the shader formula that the unit tests
  pin). `UiRenderer::set_text_contrast(TextContrast)` sets it; the default
  is `TextContrast::GPUI` (gamma 1.8, enhanced contrast 1.0), and
  `TextContrast::OFF` draws coverage as before. Icons share the shader and
  get it too; soft edges (shadows, glows) don't. `tests/text_contrast.rs`
  (GPU, ignored) checks that light-on-dark text gains about 17% ink, dark-on-
  light text changes by under 6%, and soft edges are untouched, and writes
  `test_output/text_contrast.png` (off left, on right). As the original note
  said, it makes text denser, not sharper: it complements grid fitting.

## 2026-10-09 — The rest of Forge's charts (`components/data`)

Built from Forge's `LineChart`, `ScatterPlot` and `BarChart`'s overlay
(`*.jsx`, `*.prompt.md`, `linechart*.card.html`). The gallery now covers 77
of Forge's 83 components.

- [x] **Shared chart frame** — `widgets/chart.rs` holds what `BarChart` and
  `LineChart` share: `nice_max`, the axis in thirds and its gutter,
  gridlines and axis labels on either side of a plot `Rect`, the empty
  captions, the "now" tick, legend rows, the tooltip surface and its rows,
  and the line pieces (a stroke over its halo, dots, the hovered dot, line
  swatches). `BAR_CHART_HEIGHT` is now `CHART_HEIGHT`. `widgets/chart_time.rs`
  ticks a time axis on whole local hours, days, Mondays or months (the finest
  that fits) from a fixed UTC offset, and writes the tooltip's date.
- [x] **LineChart** (`data`) — `LineChart::new(&[LineSeries], &format)` with
  `.x(&[f64])` (indexes or epoch ms), `.time(offset_secs)`, `.current(i)`,
  `.labels(..)`, `.long_labels(..)`, `.x_format(..)`, `.height(..)`,
  `.hovered(..)`, `.hovered_series(..)`, `.legend(bool)`, `.reference(y)`,
  `.reference_label(..)`, `.empty_labels(..)`; `measure_height`, `draw ->
  LineChartOutput { hovered, hovered_series, height, tooltip }` and
  `draw_tooltip(&LineTooltip, ..)`. A `LineSeries` is a 1.5px line over a
  3.5px halo, broken at `None` (a lone point is a dot), with optional
  `dots` (hidden past one per 4px), a fading `area` and `estimated` dashes.
  Hover snaps to the nearest x with a guide; past two points a pixel each
  column keeps its lowest and highest, so 100,000 points draw like 800.
- [x] **LineChart timeline extensions** — `.step_after(bool)` holds reported
  observations until the next x, `.y_gutter(px)` fixes a shared alignment
  gutter (including empty charts), `.markers(&[LineMarker { x, label, detail }])`
  draws vertical events with thinned captions. `hovered_marker` and
  `marker_tooltip` identify original events; `draw_marker_tooltip` paints details.
  Dense steps retain first/last and min/max per pixel column; gap columns are
  conservatively disconnected. Marker geometry is pixel-bounded and scratch
  allocation is per draw, never per observation.
- [x] **BarChart overlay** — `.overlay(BarOverlay { label, color, values,
  max, format })`: a line with dots through the bar centres on its own
  right axis, broken at `None`; a legend entry ("RIGHT AXIS") whose hover
  (`BarChartOutput::hovered_overlay`, `.hovered_overlay(bool)`) fades the
  bars, a series' hover fading it; a tooltip row. Tooltip labels now sit 8px
  after their swatch, as Forge has them (they were 6px).
- [x] **ScatterPlot** (`data`) — `ScatterPlot::new(&[ScatterPoint], &format)`
  with `.color(..)`, `.height(..)` (`SCATTER_HEIGHT`, 110), `.reference(y)`,
  `.reference_label(..)`, `.x_labels(..)`, `.min_points(n)`,
  `.empty_labels(..)`, `.flagged_label(..)`, `.hovered(..)`; `draw ->
  ScatterPlotOutput` and `draw_tooltip(&ScatterTooltip, ..)`. Readings in a
  sunken well on a nice axis with 8% headroom, x over 0..1 or the readings'
  span, flagged ones amber and on top, hover within 10px, and under the
  minimum an empty state over the readings at half strength.
- [x] **The gallery's chart tooltips were drawn 13,000px up the page.** Its
  `BarChart` cell kept them inside the first 4,000px, from when the page was
  that short; they now stay inside the whole page (`PAGE`). The new cells
  draw the Forge cards' own data from the cards' seeded generator.
- [x] **`DrawList::triangle_strip`** — a strip of coloured corners, each
  shared by the triangles beside it. `LineChart`'s area and `CurveEditor`'s
  fill use it, drawing the same triangles from a third of the vertices (the
  2,000-point line chart's soup went from 10,320 vertices to 3,442).
- [x] **Benches** — `ui_stress`'s `charts_build` / `charts_render` gained
  `bar_chart_overlay`, `line_chart` (30 to 100,000 points, three series, one
  dotted and one dashed), `line_chart_hovered` and `scatter` (14 to 10,000).
  The line chart's per-column reduction keeps each extreme's value with it
  and finds the column with one multiply. On 2026-10-09 (load average ~15,
  so only rough): building `line_chart/100000` ~3 ms, `/10000` ~0.8 ms,
  `scatter/10000` ~0.3 ms; rendering `line_chart/100000` ~1.5 ms and
  `scatter/10000` ~0.7 ms.

## 2026-10-09 — Frames only when something changed (for agent-ui)

agent-ui's desktop now ticks at the display's rate but builds a frame only
when something could have changed. gameui gained what a host like that needs.

- [x] **`DrawList::repaint_after(seconds)` / `animating()` / `next_repaint()`**
  — what was just drawn says when it changes on its own; the earliest wins,
  `clear` drops it, so a request lasts the frame that drew it.
  `LayerStack::next_repaint()` is the earliest over every layer.
- [x] **Widgets that move ask for themselves** — `ScrollView::begin` reports a
  glide still in flight; `busy::{skeleton, spinner, dots}` ask for the next
  frame. `indeterminate_next_step(elapsed)` says when an indeterminate
  `ProgressBar` next steps.
- [x] **`UiState::tick_clocks(input, dt)`** — ages the toasts and the tooltip
  hover delay on ticks that build nothing (`begin_frame` uses the same step),
  so a host that skips frames doesn't lose the time to `MAX_DT`'s clamp: a
  2 s toast took ~20 s to go without it. Not the hover/press animations: one
  in flight asks for every frame, and ticking the store twice without a frame
  between reaped every entry.
- [x] **`UiFrameResult::next_deadline` is enough to schedule on** — `0.0` now
  means the next frame, and wins over later deadlines. An in-flight hover/press
  transition reports `0.0` rather than its end (a host that woke only at the
  end drew a jump, not a fade); `needs_repaint` is `next_deadline.is_some()`.
- [x] **`ClickTracker::hold_due_in(time)`** — when a press still held latches
  `mouse_held`, so the frame that sees it is built.

## 2026-10-13 — Focus and popover fixes (from the gpui comparison)

- [x] **P2 — Focus can stay on a widget that is no longer drawn.**
  `FocusState::end_frame` drops focus whose id was not registered this frame,
  in the base order or any layer's. Focus given by `focus()` / `request()`
  gets one frame of grace, so a dialog can focus its field before the field
  is first drawn. Tab after the focused widget went starts from the first.
- [x] **P2 — Show the focus ring only after keyboard navigation.**
  `FocusState::focus_visible()`: set by any nav direction (Tab and arrows,
  so gamepads show rings too), cleared by a mouse press; programmatic focus
  keeps the current mode, and `set_focus_visible` lets an app seed it.
  `DrawContext::draw_focus_ring` and radio's own ring read it; text wells
  still show focus by their border.
- [x] **P2 — Popovers don't flip when there is no room.**
  `place_popover(anchor: Rect, size, bounds, side) -> PopoverPlacement
  { body, side }` flips to the other side when the preferred one doesn't
  fit, takes the roomier side when neither does, and keeps the body inside
  `bounds`. `Dropdown` flips its list up the same way and shows only the rows
  that fit; `DropdownState::open_list_rect` takes the bounds.
  `UiState::set_screen(width, height)` gives widgets drawn through
  `UiContext` the screen size (it was 0×0, so toolbars, menubars and
  dropdowns there couldn't keep popups on screen).
- [x] **P2 — A bare `DrawList::new()` scans every system font.** Every
  `shared_font_system()` (so every `DrawList::new()` and
  `TextMeasurer::new()`) ran `FontSystem::new()`, reading the host's font
  folders; and a fresh font system's first text in a new style opened every
  system font file whose weight differed, to read its weight axis. Now
  `system_font_db` reads the folders once per process and maps each font file
  once; each font system gets its own copy of that database (its own loaded
  fonts and caches, as before) sharing the mappings. The lib tests went from
  ~156 s to under 10 s; in an app, a new text style no longer reopens the
  font files.

## 2026-10-05 — Retained hits leaked through modal and popup layers

- [x] **P1 — A focusable `Pressable` (or `Checkbox`) under a modal or popup
  was clicked when the base context had an `InteractionScene`.** The scene
  picks its winner from geometry, and modal/popup layers register none, so
  the retained path ignored `LayerStack::input_for_base`'s verdict. Closed by
  `Response::for_input(&InputState)`: a retained response loses its pointer
  state (hover, press, click, release, hold, local position, wheel) when the
  input is consumed, keeping id, bounds and `resolved`. `Pressable` and
  `Checkbox` pass their retained responses through it; the menubar, which
  needs hover-to-switch under its own blocker, deliberately does not.
  Regressions: `a_retained_key_under_a_modal_is_not_pressed`,
  `a_retained_checkbox_under_a_popup_is_not_clicked`.

## 2026-10-05 — `hello_ui` / `event_driven_ui` example fixes

- [x] **P2 — `hello_ui` example: overlapping layout + per-frame `LayerStack`.**
  Both examples now keep one `LayerStack::with_font_system(fonts.clone())`
  on the host's GPU state and `clear()` it each frame. They also divide
  `CursorMoved` by the window scale factor, because the UI lays out in
  logical px and the pointer was off on HiDPI. `hello_ui` lays out in
  logical `screen_w`/`screen_h` in a 960×540 window and its rows no longer
  overlap. Its font-stack snippet called `ui.translate` *before*
  `ui.push()`, so the shift leaked into every later draw and pushed the
  rotated badge, drag box and double-click box off-screen. The translate now
  sits inside the push/pop.

## 2026-10-11 — Timeline and viewport gizmos (Forge `components/timeline`, `components/viewport`)

Built from Forge's `timeline.card.html` and the viewport cards, for the
editor. Coverage 85 of 91.

- [x] **Key list** — `KeyState` (`src/keys.rs`, `Key::Char('M')` letters are
  upper-case) on `InputState::keys`: `key_event(key, down)`, `is_down`,
  `was_pressed`, `was_released`, `pressed()`, `end_frame()`,
  `without_edges()`. `Accelerator::matches(&InputState)` checks a shortcut
  against it. Tracked in `docs/design/menubar.md` Phase 4.
- [x] **Tokens** — `StyleKey::AxisX/Y/Z`, `AccentRing`, `AccentGlow`,
  `WarnSoft`, `WarnBannerInk`, `WarnRule`, and the latch face
  (`LatchFaceTop/Bottom`, `LatchShade`, `LatchHighlight`, `OnLatch`) behind
  the new `Tone::Latch` and `latch_ink`. `ChromeTheme::hud`
  (`FloatingSurfaceChrome`) and `ChromeTheme::timeline` (`TimelineChrome`:
  ruler, label column, grid, ticks, key spans, hold bars), so presets re-skin
  both. `ContextMenu::with_min_width(..)` and `ContextMenuState::open_above(x,
  bottom)`.
- [x] **HudBar / HudKey / HudSep / HudSelect** (`viewport`) — `HudBar::new(id,
  &[HudItem])` with `.vertical()`, `size(..)`, `draw(origin, &mut HudState,
  ctx) -> HudBarOutput { rect, hovered, clicked }`. Items are
  `HudItem::Key(HudKey::new(label).on(..).mono().enabled(..).width(..))`,
  `HudItem::Separator`, and `HudItem::Select(HudSelect::new(&[HudOption],
  selected).caption(..).up())`; `HudOption` has `.short(..)`, `.shortcut(..)`,
  `.disabled(reason)`. `HudState` owns the open radio sheet:
  `begin_frame`, `push_open_layer`, `draw_open_layer -> Option<HudChoice {
  bar, item, option }>`, `is_open`, `close`. `hud_glass(list, s, rect)` paints
  the panel. No backdrop blur (open in TODO.md).
- [x] **ViewGizmo** (`viewport`) — `ViewGizmo::new(drag_id,
  ViewRotation).size(..).ortho(..).view(Some(name)).ortho_toggle()`,
  `outer_size(..)`, `draw(rect, &mut ViewGizmoState, &mut DragCapture, ctx)
  -> ViewGizmoOutput { disc, hovered, snap: Option<AxisDir>, orbit: [yaw,
  pitch], toggle_ortho, dragging }`. `ViewRotation` is the camera's 3×3
  rotation: `from_rows`, `from_yaw_pitch`, `project`, `aligned_axis`.
  `AxisDir` (six directions) gives `rotation()`, `yaw_pitch()`, `view_name()`.
- [x] **TransformGizmo** (`viewport`) — `TransformGizmo::new(drag_id,
  ViewRotation).mode(GizmoMode::{Move, Rotate, Scale}).basis(..).size(..)
  .units_per_px(..).snap(TransformSnap { translate, rotate, scale })
  .active(..)`, `bounds(pivot)`, `draw(pivot, &mut TransformGizmoState, &mut
  DragCapture, ctx) -> TransformGizmoOutput { hovered, dragging, event }`.
  A `TransformEvent { phase: Start/Drag/End/Cancel, mode, handle, value }`
  carries the whole-drag `GizmoValue` (translate, rotate degrees, or scale);
  `GizmoHandle` covers the axes, the plane squares, the centre square (free
  move or uniform scale) and the view ring in rotate mode.
  Escape cancels.
- [x] **TransformReadout / SelectionMarquee / MeasureLine / ViewportStats**
  (`viewport`) — `TransformReadout::new(handle, value)` or `::from_event(..)`
  with `.unit`, `.precision`, `.snap`, `.typed`, `.hints`, then `size`,
  `rect`, `draw`. `SelectionMarquee::new(from, to).mode(MarqueeMode)
  .count(n)` with `rect()`, `badge_rect(..)`, `draw(list, s)`.
  `MeasureLine::new(a, b).label(..).snapped(a, b)` with `label_rect`, `draw`.
  `ViewportStats::new(&[StatRow]).title(..)`, `size`, `draw(list, s, origin)
  -> Rect`; `StatRow::number(label, v).budget(..)` turns warn-coloured over
  budget, `StatRow::text(..)`, `.warn(..)`.
- [x] **Timeline** (`timeline`) — `Timeline::new(id).length(..).fps(..)
  .header_width(..).editable().markers_editable().range_editable()`,
  `draw(rect, &mut [Track], &mut Vec<Marker>, &mut TimelineState, &mut
  DragCapture, ctx) -> TimelineOutput { edits, frame_changed, hovered }`.
  Track data is edited in place and every change comes back as a
  `TimelineEdit` (keys moved/deleted/added, mute, lock, marker
  add/move/rename/delete, range) for the caller's undo stack. `Track::new(id,
  label).group().depth(..).color(..).muted(..).locked(..).keys(..)` with
  `Keyframe::new(t).interp(Interp::{Ease, Linear, Hold})`. `TimelineState`
  holds the frame, playback (`playing`, `looping`), `range`, `zoom`
  (`TIMELINE_DEFAULT_ZOOM`), `scroll`, `selection: Vec<KeyRef>`, collapsed
  groups and the selected marker; it advances playback itself. Pointer: click
  and Shift/Ctrl-toggle keys, marquee, drag (Escape cancels), double-click to
  add, scrub the ruler, drag markers and range brackets, Ctrl+wheel zoom
  about the pointer. Keyboard: ←/→, `,`/`.`, Home/End, Space, Delete, M
  (marker, then rename), Ctrl+A, `+`/`-` zoom (Fit is a transport button),
  Escape clears the selection. Rows and keys outside the view
  are culled. `timecode(frame, fps)` formats the readout.

## 2026-10-15 — Perspective-aware TransformGizmo (for mesh-forge)

- [x] **TransformGizmo through the scene camera.** `TransformGizmo::new(id)`
  no longer takes a rotation; each `draw(view: GizmoView, state, drag, ctx)`
  says how it is seen: `GizmoView::Screen { pivot: [x, y], rotation }`
  (orthographic, `units_per_px` per px, the old behaviour) or
  `GizmoView::Camera { pivot: [x, y, z], camera }`. `bounds(view) ->
  Option<Rect>` is `None` while the pivot is behind the eye.
  `GizmoCamera::new(view_proj, viewport)` takes a column-major matrix in
  wgpu clip space and a logical-px viewport (`world_to_screen`'s
  conventions; perspective or orthographic, not reversed depth), with
  `project(world) -> Option<[x, y, w]>` and `ray(px) -> Option<GizmoRay {
  origin, dir }>` for the caller's own picking. Both views share one path:
  arms, plane squares and rings are world geometry projected through the
  view and kept `size` px long at the pivot's depth; a drag meets the
  pointer's ray with its constraint, frozen at the press (an axis: the
  plane holding it that faces the eye; a plane square: its plane; the
  centre: the plane facing the eye), so it tracks the pointer at any angle,
  zoom or viewport, and applying the value each frame does not feed back.
  A ray that misses (an axis pointing at the eye, a grazing plane, a hit
  behind the eye) holds the last value. Geometry nearer than a tenth of the
  pivot's clip `w` is cut; a pivot behind the eye draws nothing and cannot
  be grabbed, and a drag on goes on until released or cancelled. Rotation
  still follows the pointer's angle about the pivot on screen. Gallery:
  four camera cells over a projected ground grid.

## 2026-10-16 — Draw-call batching (`docs/design/draw-call-batching.md`)

- [x] **`cargo build -p wgpu-gameui --no-default-features` fails** (noted
      2026-10-15). The file dialog is gated on `phosphor-icons`, the test
      targets that need a GPU or icons declare `required-features`, and
      `publish.yml` builds the library with `--no-default-features` and runs
      clippy on it.
- [x] **P1 — Measure draw-call batching before building anything** (from
      "Learned from gpui"). Measured on 2026-10-16 (the doc's "Measurement"
      table: 1,000 labelled boxes took 2,000 draw calls and 6.6 ms to encode,
      against 0.8 ms grouped), then built: `DrawOrder` gives each unit an
      order from what it overlaps, `DrawPlan` groups each order's units by
      pipeline and texture, and the renderer uploads each family once per
      list and draws a call per batch. `RenderStats` gained `batches`,
      `units_ordered`, `order_overlap_tests` and `order_cell_visits`;
      `UiRenderer::set_paint_order` (feature `paint-order-oracle`) draws the
      old way for comparison.

## 2026-10-23 — Forge cursors

- [x] **The design system's cursors.** `assets/cursors/cursors.css` is Forge's
      `tokens/cursors.css`, vendored unchanged; `build.rs` decodes its 35
      cursors (SVG, hotspot, native fallback) into a table. `CursorIcon` is now
      the Forge set in its order (`ALL`, with `name`, `hotspot`, `fallback`,
      `svg`), and the feature `forge-cursors` (default, `resvg`) adds
      `CursorIcon::image(scale) -> CursorImage`: straight-alpha RGBA, the
      side `CURSOR_SIZE × scale` rounded, the hotspot scaled with it. The old
      resize names became Forge's (`EwResize`, `NsResize`, `NwseResize`), and
      `Splitter` asks for `ColResize` / `RowResize` as Forge's Splitter does.
      The designer and `hello_ui` map to winit's native cursor through
      `fallback().parse()`. Gallery: Foundations / Cursor.
- [x] **P3 — Full IME support.** agent-ui turns the window's input method
      on while a field asks for it (`take_ime_request`) and puts the
      candidate window at its caret; `Ime` events already reached the field
      through `HostEvent`. The caret rect a field reports is now on screen
      (through the draw list's transform), so a field in a scrolled view
      places it where it shows.
- [x] **Text a selection never saw drawn.** `TextSelection::has_text_in`
      and `remember` let a host hand over the text of blocks it skipped (a
      virtualized list's rows scrolled past in one jump), and `began` says
      when the selection started over, so the host knows to look again.

## 2026-10-29 — Prompt dialog

- [x] **A prompt opened again empty panicked on the first key.**
      `PromptDialogState::open` cleared the field's text but not its caret,
      so after a longer value the caret sat past the end and typing inserted
      out of bounds. It now empties the field with `TextInput::clear` first.
      Found by agent-ui's New File prompt.

## 2026-10-29 — Code editor follow-ups (`docs/design/code-editor.md`)

- [x] **Word delete** (Option/Ctrl-Backspace and Delete), **long non-ASCII
      lines** windowed like ASCII ones, and a **sideways scroll width that
      shrinks** after an edit: ede1408 and 4e9c726.
- [x] **Diagnostics.** `Diagnostic` (byte range, `Severity`, message, code)
      and `CodeEditor::set_diagnostics`; ranges follow the edits made since
      (`Diagnostics::follow`, fed from the same `take_edits` as the parser).
      Drawn per line in view: a wavy underline over the visible columns only
      (`marks::wave`), the worst problem's row wash, gutter dot and number
      ink; the caret line's band gives way to a wash. The message shows on
      hover over the underline or the dot, and the status strip counts
      errors and warnings (a click jumps to the next, wrapping).
- [x] **Completion.** Opens as a word is typed or on Ctrl-Space (the real
      Control key on macOS: new `InputState::control_down`); offers the
      host's items (`set_completions`), `Language::keywords` and the
      document's other words, gathered once as the list opens. Up/Down,
      Enter/Tab, Escape, a click or hover on a row; a function gets `()`.
      `CodeEditorOutput::completion_asked` tells the host Ctrl-Space was
      pressed. The list and the message are drawn by
      `CodeEditor::draw_layers` on tooltip layers, so they never take the
      keyboard from the editor.

## Performance review follow-ups (Codex + Antigravity, 2026-11-08)

- [x] **Fill-only `build_unit`.** A text command whose blocks have no shadow or
      glow builds each block with `MsdfPrepared::build_fill_unit`, which walks the
      placements once (the fill sweep) and records the same empty shadow and glow
      ranges the three-sweep path did.
- [x] **Compact `GlyphPlacement`.** A placement is `tile`, pen, baseline, size and
      fill (about 76 B, was about 176). The block's clip, outline, shadow and glow
      are one `BlockEffects` per block, in `MsdfPrepared::block_effects`.
- [x] **`draw_box::analytic` fast path.** Untransformed chrome and stripes take
      their bound from `Points::translated_rect` (the same corner values and float
      margin as the four-corner path) and `reach_holds` checks its floats without
      a branch apiece. Measured gain at 10,000 cells is within noise (about 1%).
