# wgpu-gameui TODO

Consolidated from two independent audits (Claude + Codex) on 2026-04-26 of the
~2,630 LOC source tree just extracted from citybuilder. Both audits agreed on
the same major gaps. Items grouped by category and tagged with priority:

- **P0** — blocks 1.0 / blocks Teardown-API port
- **P1** — important, but the lib is usable without it
- **P2** — nice-to-have

Use this as the working backlog for the package. Cross items off as PRs land:
a finished item moves to [TODO_DONE.md](TODO_DONE.md) with a short note
describing the API that closed it, so this file stays the list of what is
still open.

---

## Forge web: keyboard gaps the ports keep from upstream (2026-12-18)

The web ports (`web/packages/forge-solid`, `docs/design/forge-web.md`) follow
the Forge DS JSX, including where it has no keyboard or ARIA path. Found
porting Forms, Layout, Feedback, Data, Chrome, Windows, Dialogs, Mobile,
Inspector, Settings, Sidebar and Palette; fixing them means a DS change and a
snapshot refresh, or a port deviation, which is Bart's call.

- [ ] **Dropdown's trigger can't be reached or opened from the keyboard**: a
      plain `div` with `onClick`, no `tabIndex`, no arrow keys over the rows,
      no `listbox`/`option` roles.
- [ ] **ComboBox has no arrow keys or Enter** over its matches, and no
      `combobox` role.
- [ ] **TagInput's × and VectorField's axis tags are mouse-only.**
- [ ] **ProgressBar has no `progressbar` role** or value attributes.
- [ ] **Group's header is mouse-only** (no `tabIndex`, no `aria-expanded`).
- [ ] **Breadcrumb's crumbs and Pager's cells are mouse-only** `span`s.
- [ ] **Splitter has no keyboard resize** and no `separator` role.
- [ ] **DocumentTabs' close × is mouse-only**: a keyboard user can't close a
      document, and its tabs are all Tab stops (no roving tabindex or arrows,
      unlike SpanTabs).
- [ ] **ScrollArea's scroller isn't focusable**, so its content scrolls from
      the keyboard only through focusable children.
- [ ] **Tooltip opens only on mouse hover**: not on keyboard focus of its
      host, and it has no `role="tooltip"` or `aria-describedby`, so its label
      never reaches a keyboard or screen-reader user.
- [ ] **Toast isn't announced**: no `role="status"` or live region.
- [ ] **Tree, Table, DragList and AssetGrid have no keyboard path**: no
      focus, no arrow keys, no Enter/Space (the port gave them positional
      ARIA for virtualisation, but only ListView moves by key). Tree can't be
      opened or closed, DragList can't be reordered, without a mouse.
- [ ] **Table's header sort is mouse-only**, and has no `aria-sort`.
- [ ] **Chart hover is mouse-only** (LineChart, BarChart, ScatterPlot,
      Waffle's legend): the tooltip's values never reach a keyboard or
      screen-reader user, and the charts have no text alternative.
- [ ] **Chart y-axis labels wrap under Overlay** (LineChart's "90 ms"):
      upstream sizes the gutter at 6px a character, which Overlay's larger
      meta text overruns. BarChart and LineChart share the estimate; a
      measured gutter would be a port deviation.
- [ ] **MenuBar is mouse-only**: its titles aren't focusable, there are no
      arrow keys across the bar, and no `menubar`/`menuitem` roles. Escape
      closes an open menu.
- [ ] **MenuSheet (so ContextMenu and MenuBar's menus) has no arrow keys,
      Enter or `menu` roles**: a keyboard user can open neither a context
      menu nor a submenu, and can only close one with Escape.
- [ ] **StatusBar's dock toggles and detail zones are mouse-only**: the zone
      is a `role="button"` span with no `tabIndex`, so its drop-up never opens
      from the keyboard; the toggles are plain spans.
- [ ] **DockPanel's tabs and header keys (maximize, close) are mouse-only**,
      with no `tablist`/`tab` roles, and its rows have no focus or keys.
- [ ] **FloatingWindow's title keys (shade, dock, close) are mouse-only
      spans**, so a keyboard user can't close or shade a window; moving and
      resizing are mouse-only too.
- [ ] **Console's rows can't be expanded from the keyboard**: a row's detail
      opens on click only.
- [ ] **ToolRail's drag-to-dock is pointer-only** (its tools are focusable
      Keys).
- [ ] **FileDialog's places, breadcrumbs and column headers are mouse-only**
      spans (sorting, a place, or a crumb can't be reached by Tab), a
      favourite's unpin × shows only on hover, and the listing has no
      `listbox`/`option` roles or `aria-activedescendant`, so a screen reader
      hears nothing as the selection moves.
- [ ] **FileDialog traps no focus**: unlike Modal, Tab leaves the dialog for
      the page behind it.
- [ ] **No focus ring on ListSection's fold row or Composer's context
      meter**: upstream sets `outline: none` and draws no ring, so keyboard
      focus is invisible on them. (AppBar's cells and ListRow have one since
      `0a00917`; `TODO_DONE.md`.)
- [ ] **TouchSheet traps no focus**: Tab leaves the sheet for the page behind
      the scrim. (It takes focus when it opens since `0a00917`.)
- [ ] **TouchSheet's form card is 2px wider than `width`**: a content-box
      card with a 1px border (562px for 560).
- [ ] **Four tokens no theme can set**: `--surface-well` (Composer),
      `--warn-text` (ListRow), `--z-modal` (TouchSheet) and `--dur-fast`
      (ViewGizmo's knob hover) are read with fallbacks but defined by no DS sheet, so Forge and Overlay both get
      the fallback (`lint:ports`, `UPSTREAM_FALLBACK_ONLY`).
- [ ] **Overlay's translucent `--surface-app` shows through stacked mobile
      panes**: SplitView's pushed detail and ListSection's sticky bars rely
      on it being opaque, so under Overlay the list shows through them.
- [ ] **ColorPicker's plane and hue strip are pointer-only**: no focus, no
      arrow keys, no `slider` role (the hex field is the keyboard path).
- [ ] **CurveEditor and GradientRamp are pointer-only**: a key or stop
      can't be focused, moved, added or deleted from the keyboard, and
      neither has a role.
- [ ] **CodeEditor keeps Tab**: Tab and Shift-Tab indent, and nothing
      (not even Escape with no popup open) lets focus leave by keyboard.
      Its completion popup has no `listbox`/`option` roles or
      `aria-activedescendant`, and the diagnostic tip is hover-only.
- [ ] **PropertyRow's scrub label and PropertyGroup's header are
      mouse-only** (the field and its step keys are focusable).
- [ ] **FileField's well opens the browser on click only**; its clear and
      browse Keys are focusable.
- [ ] **NodeCanvas has no keyboard wiring**: nodes select and delete from
      the keyboard (Tab opens NodeSearch), but a wire can only be drawn,
      unplugged or rerouted with the pointer, and the minimap is mouse-only.
- [ ] **Timeline's keys and a group's ▾ aren't focusable** and have no
      roles: the transport and key-stepping keys work on the focused
      timeline, but a single key can't be selected or moved without a mouse
      (Ctrl+A and Delete are the only keyboard edits).
- [ ] **FrameGraph's bars and ZoneTimeline's zones are pointer-only**
      (hover, click, drag): the canvas has no text alternative.
- [ ] **DockSection's header is mouse-only**: no `tabIndex`, no
      `aria-expanded`, so a section can't be collapsed from the keyboard.
- [ ] **HotkeySheet's rows are mouse-only** (a click edits that binding),
      and neither it nor CommandPalette traps focus: Tab leaves for the page
      behind.
- [ ] **Callback props read in handlers leak with an inline ternary over
      reads** (README, "A prop a handler reads…"): the package's own code
      hoists them, but an app writing `onBack={a() ? props.x : props.y}`
      leaks a memo per event. Reading every prop in a handler through a
      throwaway root would close it for apps too; Bart's call whether that
      is worth a library-wide helper.
- [ ] **The gallery scrolls sideways at phone width**: desktop stories
      (Console, StatusBar, the charts, the dialogs, the tab strips, Splitter,
      FloatingWindow) are wider than 390px. The mobile stories fit.

## Forge web: CodeEditor's text input past ~10 000 lines (2026-12-18)

- [ ] **The full-text textarea is the floor**: CodeEditor's own work per
      keystroke is bounded (a line or two re-split and re-tokenized, only
      that row repainted, 10–15 ms of scripting at 100 000 lines), but
      Chromium takes time in proportion to the document to edit and repaint
      the `<textarea>` holding all of it, as upstream draws it: about 15 ms
      per keystroke at 1 000 lines, 28 ms at 10 000, 90 ms at 30 000 and
      85–330 ms at 100 000 (bare textarea, headless, design doc
      "Performance"). Bart's call between: (a) accept it and document a
      ~10 000-line budget; (b) a windowed textarea holding only the lines
      near the view, with select-all, cross-window selection, undo, find and
      IME at the window's edges built in-house; (c) a `contenteditable`
      line-per-row surface with an in-house selection and input model (the
      CodeMirror-6 shape, built ourselves per the DS README's "build it
      in-house" rule). (b) and (c) are each a project of their own.
      The Phase 5 benches (production build, quiet machine) put a keystroke
      at 5.5 ms against the textarea's 5.0 at 10 000 lines, and at 59 ms
      against 62 at 100 000. Mount takes 44 ms against 42 at 10 000 lines, and
      441 ms against 418 at 100 000. The floor is the textarea at both sizes.

## Forge web: over a frame in the Phase 5 benches (2026-12-19)

See `docs/design/forge-web.md` → Performance → Benchmarks. The numbers come
from `web/bench/baseline.json`, and `pnpm bench:compare` reruns them.

- [ ] **HotkeySheet at 2 000 rows**: every row stays mounted in CSS columns.
      Mount takes 104 ms and a filter 70 ms; at 300 rows they take 17 and
      11 ms. Bart's call between:
      - (a) in-house masonry columns, windowed per column;
      - (b) `content-visibility: auto` on each group, which cuts layout but not
        the scripting;
      - (c) lowering the documented budget to a real keymap (about 300 rows).
- [ ] **Timeline rig whole-view jumps**: mount takes 76 ms, a jump to a new
      vertical region 65 ms and a horizontal one 50 ms. Each jump replaces
      about 3 200 key elements, and their layout alone takes about 17 ms.
      Wheel steps fit (10 and 14 ms). Bart's call between:
      - (a) canvas-painted lanes with hit-testing done in math, a rewrite of
        the lane body whose tests would move off `data-key`;
      - (b) rows and keys pooled by slot (`Index`), so a jump reuses elements;
      - (c) one element per key, about 2× faster but still over a frame;
      - (d) accepting a jump costing 3–4 frames.
- [ ] **CodeView at 100 000 lines** mounts in 45 ms, against 8 ms at 10 000. It
      keeps all 1 563 chunks in the document so find-in-page and selection
      work. Windowing the chunks fits a frame but loses find-in-page; decide
      whether that trade is wanted.
- [ ] **Theme switch over a heavy page** takes 33 ms. That page holds ListView,
      Tree, Table, Console, BarChart, ScatterPlot, NodeCanvas and the
      Timeline rig. The switch is one attribute write with no rerender; the
      rest is Chromium's whole-page restyle plus canvas repaints. Look
      for a cheaper style invalidation (fewer custom properties read per
      element) only if switching ever needs to be live-animated.
- [ ] **FileDialog's 10 000-entry mount** takes 13–17 ms, at the edge of a
      frame. Profile it before the budget tightens.

## Ignored GPU tests failing on macOS (2026-12-11)

Found running `cargo test --workspace -- --include-ignored` on macOS (Metal);
the same failures happen at `310b59e`, before premultiplied sprites landed.

- [ ] **`batch_order::batches_draw_the_same_pixels_as_paint_order`**: batched
      and paint-order frames differ for "shadowed text around a box" (297 px),
      "rotated chrome" (118 / 22 px) and "icons over text" (65 px), all at
      scale 1.
- [ ] **`frame_oracle::the_glyph_atlas_growing_between_frames`**: 123 / 66 px
      differ (`AtlasSampling`) at scale 2.
- [ ] **The `keys.rs` doctest (line 13) doesn't compile** once run: it is a
      bare `WindowEvent::KeyboardInput { .. } =>` match arm. Mark it `text` or
      wrap it in a `match`.
- [ ] **`wgpu-gameui-media` `measure::*`** need `test_output/bench_1080p.mp4`
      (`crates/media/tests/fixtures/make.sh bench`); they could skip with a
      note when it is missing instead of panicking.

---

## Settings window follow-ups (2026-11-30)

- [ ] **A drag capture outlives a widget that stops drawing.** If the page
      holding a `SettingList` (or any widget that takes `DragCapture`) stops
      being drawn mid-drag, nothing releases the capture, so no other widget
      can start a drag until the app restarts it. `UiState::begin_frame`
      could drop a capture whose owner didn't renew it last frame.
- [ ] **`SettingList` drags have no ghost and don't scroll the page.**
      Forge's list uses the browser's drag image, and the browser scrolls
      a page while an item is held near its edge; the list only fades the
      item and draws the drop line. Auto-scroll needs `CustomFrame` to let
      a custom row nudge the page's scroll.
- [ ] **`SettingList`'s grip is a dot grid, not Forge's bold
      `dots-six-vertical` glyph**, since only the regular Phosphor weight is
      bundled (same gap as the page list's `:weight` suffix).

- [ ] **No balanced wrapping for a section's description.** Forge sets it
      with `textWrap: pretty`, which keeps a lone word off the last line;
      `SettingSection` wraps it greedily. Needs a wrap mode in the shaper
      (`WrapMode`) before the section can ask for it.

- [ ] **`SpanTabs` hard-codes its colours** (`widgets/span_tabs.rs`, the
      `STRIP_*`, `RULE`, `ACTIVE_*`, `IDLE*` and `HOVER` constants), so a
      theme can't restyle the strip the settings view draws its tabs with.
      Move them onto `StyleKey`s.
- [ ] **`SpanTabs` takes no focus.** Its tabs can be clicked but not reached
      with Tab or a gamepad; the settings view gets by with L1/R1
      (Ctrl+Tab), but a strip used on its own can't be driven from a pad.
- [ ] **`NumberInput`'s stepper separator is a hard-coded black**
      (`widgets/number_input.rs`, `[0.0, 0.0, 0.0, 0.6]`). Read it from the
      theme.
- [ ] **The settings search placeholder clips in Overlay.** The page list is
      158 px wide (agent-ui's design); Overlay's larger text cuts "Search
      settings" to "Search setting" with no ellipsis. Either size the column
      from the theme or ellipsize placeholders.

## GPU tests (2026-11-22)

- [ ] **P2 — One headless setup for the GPU tests.** About twenty files in
  `crates/core/tests/` (and the two benches) each build their own instance,
  adapter, device, target texture and readback buffer, though `HeadlessGpu`
  and its `capture` already do that. The wgpu 24 → 30 upgrade had to fix the
  same setup in every one of them. Move them onto `HeadlessGpu` (growing it
  where a test needs more, such as a custom format or several passes), so the
  next wgpu upgrade touches one place. The quad vertex buffer layout is also
  repeated five times in `render/ui_renderer.rs`; one `const` would do.

## Overlay, the default theme (2026-11-20)

- [ ] **P2 — The last widgets that hard-code Forge.** What is left after
  the sweep (see `TODO_DONE.md`) draws Forge greys or its teal on purpose
  for now, and should still move into `Theme`/`ChromeTheme`:
  the `AssetGrid` plate (`#2a3138` / `#171b20`), `CountBubble`'s ink and
  danger, the `ViewGizmo` disc, knob and chip inks (`DISC_FILL`, `KNOB_INK`,
  `CHIP_INK`), `ScatterPlot`'s default series (`oklch(.68, .1, 200)`), and
  the code crate's `CodeTheme::default` (Forge's accent hue and greys). The
  semantic hues (badge ok/warn/danger, `StatusDot`, the dialogs' danger and
  warn hints, `Severity::accent`) and the file dialog's folder hue are
  identity colours, not Forge's; they stay unless a theme needs them.
- [ ] **P2 — Backdrop blur behind Overlay glass.** The design blurs what is
  behind its glass (16px); the theme only sets the translucent fill.
- [ ] **P2 — Carved and lifted text.** The design's `--carve` and `--lift`
  text shadows aren't drawn.
- [ ] **P3 — Overlay as a preset template.** See gap 9 in
  `docs/design/theme-designer.md`.
- [ ] **P3 — Gallery chrome colours.** The gallery's own headings, labels
  and the AppShell zone outlines are hard-coded Forge blues; read the
  rendered theme instead.

## Retained-mode performance (comparison and Fable review, 2026-11-11)

From the retained-vs-immediate comparison (`bench/ui-compare/README.md`,
"Retained mode") and a Fable agent's review of it, which profiled the
renderer-only bench (`crates/core/benches/frame_compare.rs`). The headline:
a replayed 10,000-cell frame still costs the renderer about 1.55 ms, so a
tree that did no work would beat immediate mode with frame comparison on by
at most about 35%; the renderer/tree interface has to change for a large
win. Estimates below are the reviewer's, not measured. Listed in its order;
none chosen yet (Bart).

- [ ] **P2 — rerun the comparison on a quiet machine.** `rows-scrl` /
      `rows-hovr` differences are noise. The README's retained numbers
      predate the first four items done (prepared text reused, patching,
      lists only at clips, edits reported to the renderer) and text shaped
      once (`docs/design/prepared-text.md`), and the item 7
      build timings and item 5 frame means wait for it too. The effective
      columns (done 2026-11-12, see `TODO_DONE.md`) take their counts from
      the run's `effective` lines.

---

## Docs users never see (found 2026-11-12)

- [ ] **P3 — Usage docs left in private modules.** Moving the widgets' module docs
      onto their types (2026-11-12) covered the 23 modules whose types linked to
      `[module docs](self)`. Other private modules still keep their usage docs in
      `//!` and point at them in plain text ("see the module docs"), which rustdoc
      does not flag: `click_tracker`, `frame`, `drag_tracker`, `animation`,
      `render/msdf_atlas`, and in `widgets/` `field_paragraphs`, `scroll_view`,
      `drag_handle`, `hit_zone`, `status_detail`, `row_heights` and `menu_screens`.
      Move each onto its main type the same way.
- [ ] **P3 — `cargo doc --no-default-features` has 5 broken links**, to items behind
      a feature: `lib.rs:44` (`HeadlessGpu`, `headless`), `text.rs:967`
      (`render_icons`, `phosphor-icons`), `chrome.rs:251`, `:296`, `:337`
      (`GroupList`, `Timeline`, `DockStack`, `phosphor-icons`). The gate documents
      default features (what docs.rs shows), so these don't fail it.

---

## Performance review follow-ups (Codex + Antigravity, 2026-11-08)

Static reviews of `f52ea97`; none of these were measured. Impact figures are the
reviewers' guesses. Scene = `bench/ui-compare` (10k rounded rects + 2-char labels).

Frame cost in the 10k scene (both reviewers agree, or only Antigravity):

- [ ] **`Option<Arc<[…]>>` text ranges** (`text.rs` ~3246, 3341): empty ranges still cost
      two atomic increments at build and two decrements at drop per block.
- [ ] **`DrawOrder::highest()` and cell storage** (`draw_order.rs` ~165-328): per-cell
      `Vec<u32>` plus a `chain`/`filter` iterator per cell visited. Test `top` first and
      flatten cell entries into one pool.
- [ ] **Per-glyph font-key and atlas lookups** (`text.rs` ~1546, `msdf_atlas.rs` ~267):
      remember the last font id; store the resolved atlas tile on `ShapedGlyph`.
- [ ] **`BatchDraws::fill`** (`batch_draws.rs` ~72-184): hoist the per-unit `match`,
      reserve capacity, copy contiguous instance ranges in one go. Also upload via
      `write_buffer_with` so instances are not copied twice (`frame_arena.rs:78`).
- [ ] **`push_chrome_instance` identity fast path** (`draw_list.rs` ~2034): 30-float
      finiteness check and a matrix inverse per rect even for identity transforms.

Reuse across frames (the same-interface design, reviewed 2026-11-08):
[docs/design/frame-reuse.md](docs/design/frame-reuse.md) replaces the "frozen/prepared list"
item below.

Structural (larger designs; judge on the new ui-compare scenarios first):

- [ ] **Frozen/prepared list**: unchanged geometry and text repeat the whole prepare,
      order, sort, copy and upload pipeline. A caller-owned prepared list with separate
      invalidation for geometry/order, text appearance and instance data.
- [ ] **Incremental atlas upload** (`msdf_atlas.rs` ~295, `textures.rs` ~669, `atlas.rs`
      ~376): one new glyph or sprite rebuilds and uploads the whole atlas (64 MiB at 4096²).
      Track dirty regions.
- [ ] **Cull text against the viewport before layout** (`text_prep.rs` ~88-191): off-screen
      blocks are shaped and placed before being discarded.
- [ ] **Rich text**: `resolve_span_color` is O(glyphs × spans) (`text.rs` ~1357); span text
      is re-concatenated per draw (`draw_list.rs` ~2688). Normalise once into `TextContent`
      plus range styles.
- [ ] **Paragraph reuse disabled with face ranges** (`shaping/paragraphs.rs` ~42): markdown
      and highlighted documents reshape fully on every edit. Also SipHash in `plan`.
- [ ] **`FieldParagraphs::sync`** (`field_paragraphs.rs` ~139) compares the whole value on
      every call; track edit ranges. Multiline/single-line inputs build several owned
      `TextBlock`s per frame.
- [ ] **Per-widget scope-name allocations** (`button.rs` ~271, `pressable.rs` ~183): use
      static names or capture lazily.
- [ ] **Named image / nine-slice keys** allocate a `String` per draw (`draw_list.rs` ~2898,
      ~3015); intern or share.
- [ ] **Layout lookup hashes the whole content and face ranges** (`shaping.rs` ~558-617):
      cached fingerprints on immutable text/style.
- [ ] **Password mask** (`text_input.rs` ~484) allocates a `String` every frame.
- [ ] Replaced `FrameArena` buffers are kept for the renderer's lifetime
      (`frame_arena.rs:58`): memory only, not CPU.

New benchmark scenarios proposed: see `bench/ui-compare/README.md` (scenarios section).

## UI scenario follow-ups (2026-10-23)

- [ ] **Explicit test ids on hit zones** (option B in
      [docs/design/ui-scenarios.md](docs/design/ui-scenarios.md)): a `test_id`
      on `Sense` and the hit-zone registration, so a scenario can name a
      widget that has no debug scope and no text (an icon button, a drag
      handle). Scenarios use scope paths plus text until then.

## Forge cursor follow-ups (2026-10-23)

- [ ] **The designer and `hello_ui` show native cursors** (`CursorIcon::fallback`),
      not the Forge art; agent-ui's `window_cursors.rs` is the winit glue they'd
      need (sharp on macOS only with the scale-aware winit constructor).
- [ ] **Forge's in-scene `Cursor`** (`components/cursor/Cursor.jsx`): a cursor
      drawn in the scene with a tint and a label chip, for remote players,
      tutorials or "−40 wood". `CursorIcon::svg` has the art; tinting needs
      `cursors.js`'s `tint` flag, which the stylesheet doesn't carry.

## Code editor follow-ups (2026-10-16)

- [ ] **Show IME composition** (preedit) at the caret in `CodeEditor`.
- [ ] **Line moves**: Alt-Up/Down.
- [ ] **Injections** (Markdown fences, script in HTML) and **WGSL** (needs a grammar on
      Tree-sitter 0.27).
- [ ] **Diagnostics and completion from a language server**: the widget takes both
      (`set_diagnostics`, `set_completions`); the client is agent-ui's
      (`docs/design/code-editor.md`, round three).

## Video phase 1 follow-ups (review, 2026-10-14)

- [ ] **Change a YUV sprite's colour settings** without making a new sprite
      (`set_yuv_colour`: rewrite its uniform at the next flush). A stream whose
      settings arrive after the first frame needs it; until then the media
      crate recreates the sprite, which gives it a new id.
- [ ] **Chroma siting.** `fs_yuv` takes colour samples as centred between the
      brightness samples; H.264's default (and its VUI `chroma_sample_loc`)
      puts them in line with the left column, a quarter pixel sideways. Carry
      the siting in `YuvColour` and offset the colour planes' UV.
- [ ] **Refuse a nine-slice of a YUV sprite when it is registered.** Today
      `register_nine_slice` accepts it and the draw is skipped with a warning.

## Video phase 4 follow-ups (2026-10-16)

- [ ] **"Can't play this video" is in `DangerText`.** Forge colours it
      `--danger-rule`, which has no `StyleKey`; add one if the two differ
      enough to matter.
- [ ] **The placeholder's time has no letter spacing.** Forge spaces it
      0.12em; `mono_block` has no tracking.
- [ ] **The player's frame isn't clipped to its border's rounded corners.**
      A picture's corner pixels show just outside the curve; `DrawList` has
      no rounded clip.
- [ ] **Full screen can wait forever for a window that never changes.**
      `FullscreenState` ignores a report contradicting the change it is
      `awaiting`, and only a report of that state clears it. If the app's
      window change brings no resize (a window already the screen's size),
      no report comes, and a later real "not full screen" (the OS's own
      key) is dropped as stale: the owner keeps the screen over a windowed
      window until Escape. Needs some way to end the wait that isn't a
      timer: the app reporting the window's state after applying the
      change, say, if that can be told apart from macOS's stale reports.

## Video phase 3 follow-ups (review, 2026-10-16)

- [ ] **Pictures dropped around a late device start.** On Bart's Mac
      (a 44.1 kHz output with about 320 ms of latency, opening in 1.3 to
      2.4 s), the real-device test shows 8 of 60 pictures dropped, likely
      around the restart after the device opens late. Look at what the clock
      does there.
- [ ] **Open the device before it's needed.** The device opens when the
      player does, and a Bluetooth one took up to 2.4 s: an app that plays
      right after opening waits up to a second, then plays without sound
      until it's ready. Sharing one open device between players would also
      help.
- [x] **agent-ui needs the media profile lines.** `[profile.dev.package]`
      only applies at the workspace root: an app using `wgpu-gameui-media`
      should copy gameui's `opt-level = 3` for `wsola`, `rubato`, `realfft`
      and `rustfft`, or a debug build may not stretch sound in real time.
      (Done in agent-ui's root `Cargo.toml`, with `rust_h264` and
      `symphonia-codec-aac`.)
- [ ] **Reopen the device.** Any `cpal` stream error ends the sound for good
      (the picture goes on by the wall clock), including errors that don't
      stop the stream, and a new default output (headphones plugged in) isn't
      followed. Reopening on failure and on a default-device change would fix
      both.
- [ ] **Pause, seek and a new speed cut the sound.** What follows fades in,
      but what stops doesn't fade out: the stream pauses (or the ring is
      skipped) mid-wave, which can click. A fade-out needs the callback to
      play a short ramp before the pause takes effect.
- [ ] **Sound starved mid-play shows as playing.** If the worker falls behind
      on sound, the clock waits with the device, but the state stays
      `Playing`, not `Loading`.
- [ ] **The clock can step back a few milliseconds** when a callback runs
      late (the frame heard is set as is). Harmless for picture choice.

## Video phase 2 follow-ups (2026-10-15)

- [ ] **Carry the `rust_h264` chroma DC fix.** `dequant_chroma_dc` rounds
      where the standard doesn't (eq. 8-330), so chroma is ±1 off at low QP
      and `media`'s ffmpeg MD5 test fails. Details and the one-line fix are in
      `docs/design/video-playback.md`, "Phase 2 leftover".
- [ ] **A damaged index can still exhaust memory inside `re_mp4`.** Its
      `Mp4::read` sizes tables from counts in the file before checking them
      against the file's length; an allocation that fails aborts the
      process, which `catch_unwind` can't catch. Needs a check in `re_mp4`
      (offer upstream), or a sanity pass over the box sizes before handing
      it the file.
- [ ] **A video sample without a picture stops playback.** One holding only
      SEI or an access unit delimiter is `Damaged` today. Some muxers write
      them; skipping such a sample (the reorder already takes a `None`)
      would be more forgiving. A policy call for Bart.
- [ ] **Caught `re_mp4` / `rust_h264` panics still print.** `Container::open`
      and the decoders catch them, but the default hook has already printed
      the message and backtrace to stderr by then. An app that cares installs its own hook;
      the crate shouldn't swap the process-wide one.

## Chart benches on a quiet machine (noted 2026-10-09)

- [ ] **Rerun the chart benches** in `benches/ui_stress.rs` (`LineChart`,
      `ScatterPlot`, `BarChart`'s overlay) on a quiet machine: the timings
      taken on 2026-10-09 were under heavy load. The same goes for the
      `batching` group's times recorded on 2026-10-16 in
      `docs/design/draw-call-batching.md` (load average 10 to 25).

## Multi-stop gradients (noted 2026-09-29)

- [ ] **Gradients with more than two colours** (`linear-gradient(red, blue 40%,
      green)`). `Background::LinearGradient` and `DrawList::linear_gradient`
      take two stops, which is all the design comps use so far; agent-ui will
      need more at some point. The chrome instance is fixed-size (ten `vec4`s,
      no spare room for stops), so this needs either a wider instance for the
      gradient kind, or stops in a small ramp texture/storage buffer indexed
      per instance. Keep positions as CSS gives them (optional per stop,
      spread evenly when missing), and the direction/span maths of
      `GradientAxis::position` unchanged. `GradientStop`/`gradient_ramp::sample`
      (the editor widget) already model stops and could be shared.

## Gallery foundations cards (2026-09-26)

- [ ] **Draw Forge's Foundations cards in the widget gallery, from `Theme`.**
      Forge has cards for Colors (accent roles, axis tints, ink ladder,
      semantic hues, host surfaces, washes), Depth (two-line edges, key
      states, raised/sunken/floating), Focus, Motion, Spacing (radius,
      heights, gaps) and Type (carved text, Plex Sans, Plex Mono). Drawing
      them from our `Theme` would show at a glance when a token drifts from
      the design. Follow-up to the Forge-style gallery reorganization (see
      CURRENT_TASK.md).
- [ ] **Clear the gallery's debug-report problems.** The gallery writes
      `test_output/widget_gallery.debug.txt`; it lists 104 problems (113
      before the reorganization, so these are older). Errors:
      `dropped_degenerate` in CurveEditor, Toast (3) and Window (primitives
      with non-positive size); `missing_paint` in DragHandle (2), List and
      ScrollView (a reserved box that drew nothing). Warnings:
      `invisible_alpha` (5), `overflows_declared` (5), `sibling_overlap`
      (5), `near_miss_alignment` (2). Each is either a real widget bug or a
      false positive in the report; sort them out one by one.

---

## Rotated quads and circles still tessellate (found 2026-09-26)

- [ ] **Decide whether rotated `quad()` and circles should go SDF too.**
      Rotated chrome, rounded rects and outlines are now one SDF instance
      (smooth edges). `DrawList::quad` still falls back to hard-edged soup
      triangles under rotation/scale, and `circle` falls back to a triangle
      fan (circles only care about scale, since rotation doesn't change
      them). `circle_outline` no longer does: under a transform it is a
      closed analytic arc (sdf-lines Phase 4, 2026-12-14); a filled circle
      could become an arc as wide as its diameter the same way. Trade-off for quads: SDF edges are anti-aliased,
      so two rotated quads that share an edge would show a faint seam, while
      soup quads meet exactly. Circles would need the instance to carry a
      scale (or the full affine) instead of a post-transform centre.

---

## Widgets that measure text in another font than they draw (found 2026-09-26)

- [ ] **Check every `measure_text(.., None)` caller against the font its
      text is drawn in.** `measure_text` shapes in the default sans. Mono
      text measured that way comes out too narrow (the agent-ui status bar,
      chips and dock cards overlapped until they switched to
      `StyleResolver::mono_width`), and any widget drawing with
      `theme.font` is measured wrong once a theme sets that font. About 40
      callers remain (badge, breadcrumb, combo_box, context_menu hints,
      doc_tabs, panel, radio, status_bar, table, tabs, tag_input, tooltip,
      asset_grid, progress_bar, popover). For each: measure the block it
      draws (`measure_block`), or use `mono_width`/`sans_width`.

---

## Per-frame text allocations (found 2026-09-25, GroupList perf test)

- [ ] **P1 — A `TextBlock` costs 3 heap allocations to build.** Found while
      measuring `GroupList` (`tests/group_list_performance.rs`); it applies to
      every widget that draws text, every frame. The three are: the owned
      `content: String`; `style_ranges: Arc::new(Vec::new())`, which allocates
      even when empty; and `FontHandle(String)`, cloned from the theme by
      `StyleResolver::{sans,mono}_block`. Options to decide between (Bart):
      a shared empty `Arc` (or `Option<Arc<…>>`) for `style_ranges`;
      `FontHandle(Arc<str>)` so clones are free; and, bigger, borrowed or
      `Cow`/`Arc<str>` content. The GroupList perf test derives its bound from
      the measured per-block cost, so it tightens automatically.

---

## Hollow keys (found 2026-09-25, ghost plinth change)

- [ ] **The design's NumberField steppers and Toolbar keys are default-tone
      hollow keys; gameui draws them as ghost hollow keys.** Ghost keys now sit
      on the plinth like the Forge `Key` (`Material::hollow` leaves it out). The
      stepper (`number_input.rs`) and toolbar overflow key (`toolbar.rs`) were
      ghost before and stay ghost + hollow, so they look as they did. Matching
      the design means a raised default-tone face with no plinth; check it
      against Forge `NumberField.jsx` / `Toolbar.jsx` and the gallery first.

---

## Cross-notifier follow-up audit (2026-08-19)

These items came from regressions found while migrating cross-notifier to gameui.
The crate already has `SizeSpec::Fit`, constraints, reusable `LayoutResult`,
font-aware `TextBlock` measurement, `LayerStack`, animation clock plumbing,
`ScrollView`, and extensive debug reports. The work below should integrate and
harden those foundations rather than create parallel replacements.

### P1 — Complete the pipeline

- [ ] **P1 — Extend intrinsic measurement with context and two-pass container
      layout.** The first vertical slice is landed: `MeasureContext` carries the
      resolved style/font, logical constraints, scale, and wrap policy;
      `Measurement` exposes min/preferred/max, baseline, and prepared-width
      identity; reusable `MeasureBuffer::arrange_{h,v}stack_into` provides plain
      measured children, baseline rows, and explicit `WidthMismatch` diagnostics
      without remeasuring or replaying callbacks. `UiContext::measure` and
      `measure_text_button` bridge the active scope. Still outstanding: migrate
      text inputs, panels, image buttons, and list/table rows; add richer automatic
      nested propagation and same-frame measured scrolling. Design contract:
      `docs/design/contextual-widget-lifecycle.md`.

- [ ] **P1 — Make font-aware measurement the only widget-layout path.** Structured
      `TextMetrics` now reports line-box size, ink bounds, first baseline, line
      count, and width overflow; `MeasuredText` transfers its configured block to
      paint without cloning. Continue by deprecating
      default-font `measure_text` for layout and migrating remaining internal users
      (including panel, table, and progress calculations) to resolved
      `TextBlock` measurement. Return structured metrics (advance, line box, ink
      bounds, baseline, line count), and where practical reuse the measured text
      layout for painting so measurement, ellipsis, caret placement, and render
      cannot disagree.

- [ ] **P1 — Harden animation IDs and lifecycle.** Replace untyped `(u64,
      AnimSlot)` usage with scoped/typed widget IDs and generations; diagnose
      duplicate IDs and reuse by another widget kind, and support explicit
      cancellation/removal. Dynamic lists must not transfer animation state when
      items are inserted, removed, or reordered.

- [ ] **P1 — Add stable, reusable keyed layers and atomic compositing groups.**
      Avoid allocating a transient `DrawList` for every pushed layer each frame.
      Retain layer storage by `LayerId`, clear/reorder it at frame start, and keep
      stable debug/cache identity. Separately support compositing groups for
      rounded clipping, transforms, shadows, and group opacity so a translucent
      card can be composited atomically rather than making every child primitive
      independently translucent.

- [ ] **P1 — Improve the existing `ScrollView`, rather than adding another one.**
      `src/widgets/scroll_view.rs` already provides clipping, wheel input, thumb
      dragging, and caller-owned `ScrollState`, and `UiContext` exposes
      `scroll_begin`/`scroll_end`. Integrate it with measured interactive
      row/column layout so content extent can be known in the same frame instead
      of being supplied from the previous draw. Make transformed child hit nodes,
      automatic clamping after content changes, `scroll_to`/`ensure_visible`, and
      fixed headers/footers compose naturally. Migrate both cross-notifier
      settings and notification center to validate the improved API.

### P2 — Diagnostics and application ergonomics

- [ ] **P2 — Expose declarative stack layout in voxel's two Lua adapters.** Add
      mirrored `UiLayoutRow`/`UiLayoutColumn` and `UiRectBegin`/`UiRectEnd`
      bindings over the plain-data APIs, return ordered `children` plus `by_id`,
      domain-separate string/integer external IDs, reject duplicate/malformed IDs,
      and retain `UiVStack` as a compatibility wrapper. Layout remains local-space
      geometry and scripts are never replayed for measurement.

- [ ] **P2 — Extend `DebugReport` with z/input/animation diagnostics.** Include
      final command order and pass group, stable layer/z identity, clip/transform
      chain, interaction bounds, hit candidates and winner, widget identity,
      active animation slots/next repaint, and resolved font identity. Warn when
      overlapping scopes in one `DrawList` cannot preserve intended painter's
      order, and when painted and interactive bounds diverge.

- [ ] **P2 — Explain layout decisions and provide semantic test assertions.**
      Report intrinsic/measured/allocated/painted sizes, sizing policy, baseline,
      overflow amount, and the reason for ellipsis. Add helpers such as
      `assert_clean`, `assert_no_unexpected_ellipsis`, `assert_hit_target`, and
      `assert_visual_order`, with scoped exceptions for intentional clipping or
      ellipsis. Add a shared widget conformance suite covering measurement,
      painted bounds, hit bounds, constraints, font changes, disabled/focus
      behavior, scaling, and clipping.

- [~] **P2 — Add semantic form/layout conveniences on top of interactive rows.**
      Provide `FormRow`, `FormGrid`, `FieldLabel`, `Section`, `InlineError`, and
      trailing-action patterns, plus compact/application/game-menu density
      presets. Add standard text, icon, and icon+text button variants and generate
      the Phosphor enum/codepoint mapping from bundled-font metadata.
      *(First slice landed 2026-09-16: `SettingsSpec`/`SettingsForm` covered
      label|control rows, `Section` headers, and game-menu usage; on
      2026-11-30 that folded into the schema-driven `SettingsView`; text/color
      fields, `InlineError`, density presets, and generic `FormGrid` remain.)*

- [ ] **P2 — Add optional host integrations.** Provide a winit input adapter for
      logical coordinates, text/key/mouse/wheel routing, and per-window state;
      provide one surface-host rendering path for clear/load policy, `DrawList`
      or `LayerStack`, submit, and present.

- [ ] **P2 — Reuse interaction dispatch scratch.** `InteractionScene::begin_frame`
      currently allocates a fresh sorted hit vector via `collect()` every frame,
      and duplicate-ID detection scans the current regions linearly. Retain flat
      hit/ID scratch in the caller-owned scene and clear it without shrinking so
      large interactive surfaces do not pay per-frame/per-widget allocation work.

### Suggested implementation order

1. Stable widget/interaction IDs and shared paint/input ordering.
2. Emitted interaction geometry and standard widget `Response`.
3. Interactive rows/columns over the existing layout engine.
4. Measurement context and measured `ScrollView` integration.
5. Frame repaint/deadline output and robust animation lifecycle.
6. Keyed layers/compositing groups, diagnostics, and form/host conveniences.

---

## Theming / Styling


---

## Game / Teardown-Specific

- [ ] **P1 — UI sound hooks.** `UiSound`/`UiSoundLoop` and button
      hover/press sounds. **Deferred to the integrating app** (decision
      2026-06): this library is render-only and has no audio backend, so the
      app owns sound — it already gets the interaction edges it needs from the
      widget return values + `HitZoneOutput` (`clicked`/`pressed`/`hovered`/…)
      to trigger its own SFX. Re-open only if a built-in hook proves necessary.
- [ ] **P2 — Mod-friendly *widget* registration** (`register_widget(name,
      draw_fn)`), **gated on Lua integration** (decision 2026-06; tracked under
      "Beyond 1.0 → mod registry"). Widgets have heterogeneous signatures and
      there's no uniform draw-fn contract yet, and the right shape is hard to know
      without a concrete modding consumer driving the requirements — so design it
      against a real `register_widget` call site (the Lua binding layer) rather
      than in the abstract. Re-tiered from P1: not needed for 1.0 usability.
- [ ] **Out of scope but don't block:** depth-aware `DrawSprite`/`DrawLine`
      in 3D world space — keep UI overlay vs. world overlay passes
      separable.

---

## 2026-09-24 — Found during Forge design-token audit

- [ ] **P2 — Status-bar latched inset is one shadow.**
  `StatusBarChrome::latched_inset` holds only `--key-inset-latched`'s first
  layer (`inset 0 2px 4px latch-shade`); the `inset 0 1px 0 latch-hi` line
  needs a second slot. Nothing paints it yet (no latched status toggle).
- [ ] **P1 — Perf: `frame_render` is ~140× slower than its June baseline.**
  `cargo bench --bench ui_stress -- frame_render` on the RX 7900 XTX: 100
  buttons ≈ 1.16 ms, 1000 ≈ 30 ms, 10k ≈ 950 ms (criterion's stored June
  baseline had 1000 at ~0.2 ms). Reproduced identically on a clean copy of
  commit `719dc88`, so it predates the sRGB-pipeline change; `target_path`
  shows 1000 buttons at ~47 ms/frame *including* GPU wait on both target
  paths, so it is likely GPU-bound (button chrome/shadow fill?). Bisect
  between the June baseline and `719dc88`.

## 2026-09-25 — Sidebar pieces (Forge `components/sidebar`, for agent-ui)

- [ ] **P3 — SearchField scopes.** The design's latching scope key inside the
  well (and its sheet of scopes) is not built.
- [ ] **P3 — `draw_well` on box shadows.** The square well still paints its
  inner shadow as a gradient band and its under-line as a quad; moving it to
  `draw_well_rounded`'s box shadows would give one well recipe. Changes every
  input's pixels, so do it with a gallery review.
- [ ] **P3 — Ghost tone colours vs Forge.** The design's ghost key is a flat
  `rgba(255,255,255,.08)` on hover (.04 pressed), a `.1` highlight on hover
  and no highlight when pressed; gameui's ghost uses the raised key's face
  gradient and highlight tokens.
- [ ] **P3 — ListView disabled reason.** The design shows why a row is
  disabled in a tooltip; `ListRow` has no reason yet.
- [ ] **P3 — No Plex Medium.** Only Regular/Bold/Italic are bundled, and
  cosmic-text falls back to another family for weight 500, so the design's
  medium-weight labels are drawn Regular. Bundle Medium if it is wanted.
- [ ] **P3 — Table row colours.** Table's zebra (`Panel` × 1.1) and hover
  (`ButtonHover`) predate the row tokens; move them to `RowZebra` /
  `RowHover` with a gallery review.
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
- [ ] **P3 — Variable font weights.** The atlas keys glyphs by
  `(font id, glyph id)` and rasterises from the font file, so a variable font
  draws every weight at its default instance. Carry the weight into the
  atlas key and apply the variation when one is needed.
- [ ] **P3 — Docked scrollbar gutter colours.** The docked gutter and step
  keys still use the older scrollbar keys, not the Forge `ScrollArea`
  values; move them into `ScrollbarChrome` with a gallery review.
- [ ] **P3 — Key tooltips.** The design's `IconKey`s carry a tooltip (title
  plus shortcut); gameui's keys take none, so DockStack actions and the
  search clear key show nothing on hover.
- [ ] **P3 — Tree action hover literal.** `Tree::draw_action`'s hover
  overlay is a hard-coded `[1, 1, 1, 0.12]`; it should be a token.
- [ ] **P3 — Tree disabled reason.** Like ListView, a disabled node has no
  tooltip saying why.
- [ ] **P3 — Keyboard expand of a disabled branch.** A disabled branch
  expands by pointer, but the arrow keys skip it, so the keyboard can't
  reach its children.
- [ ] **P3 — `block` 0.1.6 future-incompat warning.** Every build warns
  that `block` (pulled in through the Metal backend) will be rejected by a
  future Rust; it goes away with a wgpu upgrade.

## 2026-09-26 — Pressable (Forge `Key`) replaces ImageButton

- [ ] **P2 — Disabled keys fade per element, not as a group.** A disabled
  `Pressable` fades its material and its content separately (each by
  `DISABLED_ALPHA`). Forge fades the whole key with CSS `opacity`, which
  keeps the ink-to-face contrast. Per-element fading loses it where the ink
  is darker than the face: a disabled accent `Button` or `IconKey` label is
  nearly invisible (gallery `keys/Button.png`, "Button (accent,
  disabled)"). Kept on purpose for now (Bart, 2026-09-26). The fix is real
  group opacity: draw a disabled key into an offscreen layer and blend it at
  `DISABLED_ALPHA`, if the renderer's layer/backdrop path can carry it.

## 2026-09-26 — Missing Forge components, batch A (small pieces)

- [ ] **P3 — Outset lips count as overflow in the debug report.** Wells
  with Forge's lit lower lip (`0 1px 0 rgba(255,255,255,.07)` outside the
  box: `SearchField`, `Placeholder::image`) paint 1 px below their
  declared rect, and `overflows_declared` flags each one. Either the report
  learns that a 1 px outset lip is intended, or those widgets declare the
  lip in their scope rect.
- [ ] **P3 — Our `Group` isn't Forge's `Group`.** Forge's is a *sunken*,
  collapsible card (`rgba(0,0,0,.22)`, mono-caps header with ▸ caret and a
  right-aligned summary). Ours is a raised panel with a sans title strip.

## 2026-09-26 — Missing Forge components, batch B (dialogs)

- [ ] **P3 — Dialog backdrop blur is up to the app.** Forge blurs behind the
  backdrop (3 px) and the sheet (18 px). `DrawList` can't sample the
  framebuffer, so `Modal` only exposes `MODAL_BACKDROP_BLUR` /
  `SHEET_BLUR` for the app's `UiRenderer::blur_backdrop` pass.

## 2026-09-27 — Missing Forge components, batch D (inspector)

- [ ] **P2 — Mixed Slider and Checkbox.** Forge's Slider and Checkbox have
  a `mixed` look for multi-selection (the inspector card's Rough and
  Shadow rows). Ours don't yet, so a three-object Inspector shows the
  first object's value in those rows. (Bart, 2026-09-26: a TODO, not
  batch D.)
- [ ] **P3 — Ellipsis has no slack.** `text::ellipsis_cut` cuts when the
  text is wider than its box by any amount, so a box sized to measured
  text can lose its last glyph to float rounding (the PropertyGroup bug
  above; `SpanTabs` pads its box by 0.5 px for the same reason). A small
  tolerance there would make every caller safe.

## SDF lines follow-ups (found 2026-10-08)

- [ ] **P3 — Chrome's edge ramp may match Chromium better as strokes' does.**
  Strokes ramp coverage over one screen pixel along the edge's normal
  (`stroke_coverage` in `ui.wgsl`), which roughly halved the mean difference
  from Chromium on diagonal strokes compared with chrome's `edge_coverage`
  (an L1 pixel footprint). Rotated chrome might gain the same; measure with
  `tests/analytic_shadow_browser_parity.rs` (the `gpu-chrome-shadows`
  captures) before switching.
- [ ] **P3 — Self-overlapping strokes paint their soft edge twice.** A segment
  only shares pixels out with its two neighbours, so a translucent line that
  folds back over itself (a dense chart line) is slightly darker along the
  fold. See the known limitation in `docs/design/sdf-lines.md`.
- [ ] **P3 — Where two edge ramps meet, a pixel overcovers.** `sdf_max`
  takes the nearer edge's distance, so a pixel at a dash end's corner (or a
  butt end's, or chrome's square corner) gets the smaller of two coverages
  instead of the area both edges cut: a 5 × 2 px dash covers 10.2-10.4 px².
  Chromium's area coverage would be closer to the product for axis-aligned
  edges. Measure against `fixtures/browser/sdf-lines/` (dash cases) before
  changing it, since every SDF shape shares the ramp. Found with the arc
  tests, which hold dashed arcs to a straight line's area for this reason.
- [ ] **P3 — Chromium captures for arcs.** `tests/strokes.rs` checks arcs
  against exact geometry; `fixtures/browser/sdf-lines/capture.mjs` needs Node
  and Playwright, which weren't installed on 2026-12-14. Add SVG `<path>` arc
  cases (butt/round/square caps, dashed, a wedge) to `cases.json` and capture.

## Learned from gpui (compared with ~/Projects/gpuix, 2026-10-08)

- [ ] **P2 — Cost of boxing soup per triangle.** Batching's draw boxes
      (`render/draw_box.rs`) bound a soup command by visiting every triangle
      and its three clips. A 10k-point polyline drawn as soup pays that each
      frame. Measure it with the Phase 6 bench (`docs/design/draw-call-batching.md`)
      and, if it shows, cache the bound with the command or bound the
      vertices in one pass. Measured 2026-10-16 (`batching/soup_polygon`, a
      busy machine): about 16 ns per triangle, 0.44 ms against 0.28 ms in
      paint order for one 10k-triangle command. Bart to decide whether that
      is worth the cache.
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
- [ ] **P3 — `GroupList` onto `RowHeights`.** `GroupLayout` keeps its own
      running total of row heights (headers and rows differ). Once `List`
      draws from a `RowHeights` (`docs/design/measured-row-heights.md`),
      `GroupList` could share it and its item-anchored scrolling.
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
- [ ] **P2 — Upload only the changed part of the glyph atlas.**
      `text.rs` `write_pixels` rebuilds the whole atlas pixel buffer
      (`build_pixel_buffer`) and writes the full texture whenever any glyph
      was added. gpui writes just the new glyph's rectangle. Track a dirty
      rectangle (or per-glyph rects) in `MsdfGlyphAtlas` instead of a flag.
- [ ] **P3 — Sideways scrolling, locked to one axis per gesture.**
      `InputState::scroll_delta_x` is filled in, but no gameui widget reads
      it: `ScrollView` and `List` scroll only vertically by wheel (agent-ui
      reads it itself, for code blocks in `transcript_pane.rs`). gpui
      scrolls both axes and locks a trackpad gesture to its dominant axis,
      so a slightly diagonal swipe doesn't drift sideways.
- [ ] **P3 — Spring animations.** When a target changes mid-flight,
      `AnimationState` starts the new tween from the current value (no
      jump), but the speed restarts along the easing curve, so a reversing
      panel visibly stops and starts again. gpui has springs
      (`gpui/src/spring.rs`, `SpringConfig { stiffness, damping, mass }`, a
      damped oscillator) that keep their velocity when retargeted.
- [ ] **P3 — Snap layout to whole device pixels.** gpui has
      `Window::pixel_snap` / `round_to_device_pixel` (and a stroke variant)
      for rounding positions and sizes to device pixels, which avoids 1 px
      seams and blurry edges between neighbours at fractional scale
      factors. gameui snaps glyphs (`text.rs`) and strokes (`stroke.rs`) to
      device pixels, but not layout boxes.
- [ ] **P3 — A shortcut table with contexts.** gpui binds keys to actions
      in a table scoped by context (a text field, a list, a dialog), and
      resolves "a shortcut wins if one matches, otherwise the key types
      text". gameui leaves shortcuts to each app, and agent-ui writes them
      out by hand (see its AltGr/Ctrl typing TODO, which this would fix).
- [ ] **P3 — Drag and drop that carries data.** gameui tracks a drag, but
      nothing carries a payload to a drop target. gpui attaches typed data
      to a drag (`on_drag`) and lets elements accept it (`on_drop::<T>`).
- [ ] **P3 — Accessibility through AccessKit.** gpui exposes its element
      tree to screen readers; gameui exposes nothing. Ties in with keyed
      layers ("stable, reusable keyed layers" above), since both need
      stable widget ids across frames.
- [ ] **P3 — Images loaded in the background, and vector paths.** gpui
      decodes images off the main thread and draws arbitrary paths with
      smooth edges. gameui's new `Stroke` covers lines; filled paths
      remain.

Already on this list, with gpui's answer: "Reuse interaction dispatch
scratch" (gpui walks regions in reverse paint order, no sort or
allocation) and "Stable, reusable keyed layers" (gpui reuses unchanged
parts of the previous frame). Where gameui is ahead of gpui and nothing
needs learning: scroll easing, backdrop blur, the debug report, MSDF text
sharp at any size, list selection and gamepad navigation.

## agent-ui follow-up from the layer blockers (2026-10-08)

- [ ] **P3 — Popovers are now the top modal (decide).** agent-ui's
      `usage_popovers.rs`, `task_popover.rs` and `drop_up.rs` (the status
      bar's frame and connection details) push a screen-sized modal layer
      and register a hand-made enabled backdrop on it
      (`cx.interact(BACKDROP_ID, screen, true)`) so a click outside closes
      them. Since every pushed layer blocks the scene on its own
      (`UiState::end_frame(layers)`, 2026-10-22, pointer-sense phase 2),
      they are also the top modal, which keeps Tab inside the popover (and
      does nothing when it has no focusables). Bart to decide: keep that, or
      push them as popup layers, which block the pointer but leave Tab
      alone.

## Timeline and viewport gizmos follow-ups (found 2026-10-11)

- [ ] **P2 — HUD glass has no backdrop blur.** Forge's `hudGlass` blurs the
      scene behind every HUD bar, readout and stats panel. Bart (2026-10-11):
      no blur for now. It needs a draw-list backdrop primitive, which would
      sample the frame behind a rect at its place in the draw order. That is
      the same gap as "Dialog backdrop blur is up to the app" above, and one
      primitive would close both. Until then `hud_glass` is a darker, more
      opaque fill (`ChromeTheme::hud`).
- [ ] **P2 — The timeline's marker rename field uses the theme's field
      size.** Forge edits a marker's name in place at the flag's 8.5 px mono
      size. `TextInput` can take a font (`with_font`, the theme's
      `mono_font`), but its size comes from the theme
      (`StyleKey::FontSize`), so the field is a normal 19 px field. A size
      override would fix it (then set the rename field in mono); the same
      override would suit other compact in-place editors.
- [ ] **P3 — Nearby marker labels overlap.** When the timeline is zoomed out,
      marker flags a few frames apart draw their labels over each other.
      Forge does the same. They could be staggered onto a second line, or
      shortened to the flag with a tooltip.
- [ ] **P2 — Forge's `graph` components are neither built nor counted.**
      `components/graph` has GraphNode, GraphPort, GraphWire, NodeCanvas
      and NodeSearch (the node-editor kit). The gallery's
      `FORGE_COMPONENTS` doesn't list them, so the index's "85 of 91"
      doesn't count them as missing. Add a `Graph` category with the five
      names, and build them when an editor needs them.
- [ ] **P2 — A `LayerStack::new()` scans the system fonts for every layer it
      pushes.** Without a shared font system, `make_list` gives each layer a
      `DrawList::new()`, whose `TextMeasurer::default()` builds a
      `FontSystem` of its own: about 0.15 ms a layer on Bart's Mac, every
      frame (seen in the `layer_dispatch` bench before it shared one). Hosts
      with a renderer pass `with_font_system`; tests and font-less hosts pay
      it. Share one lazily made system across the stack's layers, or make
      `new()` take the process-wide `shared_font_system()`.
