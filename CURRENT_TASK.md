# Current task: Forge on the web (2026-12-18)

Bart wants all of Forge as a web framework (SolidJS) beside the wgpu one, with
completion comparable between them, theme switching (Forge / Overlay / gameui
presets) on the web, and agent-ui/web migrated onto it. Plan, decisions and
checklist: `docs/design/forge-web.md` (keep its status current).

- Done: the design (`70ec5ad`, Codex + Antigravity reviewed); Phase 0 (snapshot
  in `forge/upstream/` at 1797569150-6948, `forge/manifest.json` with 131
  components, the Rust gallery on the manifest writing `coverage.json`: 98 of
  131 covered).
- Done: Phase 1 (`5d5cc75`..`9e724e9`): `crates/theme-css` with the token map
  (all 438 tokens), the Rust-vs-DS parity test with a shrink-only
  allowlist (9 entries since `9cc0eba`), `gameui-theme-css` (themes and presets as CSS), the layered
  static sheets, and the browser cascade fixture. One Rust fix came out of
  it: Overlay's keycap (`4cdc9e9`).
- Regenerate the package's CSS with
  `cargo run -p gameui-theme-css -- --write-checked-in`; staleness tests fail
  otherwise.
- Phase 2: the package scaffold and theme store (`9f8bb3f`) and Foundations
  (`8cb85e3`..`c729767`: `sx`, focus ring, placement, `useDrag`, fonts,
  Phosphor, CSS entry points, the CSS as strings at
  `@aeolun/forge-solid/css`) are done, and the consumer smoke fixtures
  (`1a712d7`, `web/fixtures/`, which brought `dedupeSolid()` for esbuild
  consumers), the web gallery and the coverage index (`ce77493`, and the
  commit after it): `pnpm gallery`, `pnpm coverage`. Phase 2 is done.
- Phase 3: Keys (all eight) and chrome/MenuSheet (SplitButton needs it) are
  ported, with the completion gate (`web/pending.json`, held by
  `scripts/stories.test.ts` to exactly the unported ids) and a token check
  in `lint:ports`. Forms (all 14), Layout (all 13),
  Feedback (all 11), Data (all 13, virtualised lists and canvas charts to
  the scale budget; design doc "Performance" has the measured numbers),
  Chrome (all 9; Console, UndoHistory and DockPanel's rows virtualised),
  Windows (FloatingWindow), Dialogs (all 5; FileDialog's listing
  virtualised, ProgressDialog's log appends), Mobile (all 11), and
  Inspector (4), Settings (6), Sidebar (2) and Palette (2) with
  ColorPicker are ported too, and so are Editors (CurveEditor,
  GradientRamp), Media (all 4, on `useMedia`) and Code (CodeView,
  CodeEditor, on `CodeDoc`), and Viewport (all 10), HUD (StatBar,
  ItemSlot, WorldMarker, HoverRef) and Cursor, and finally Graph (all 5),
  Profiler (FrameGraph, ZoneTimeline) and Timeline: **web 131/131, 0
  pending; Phase 3 is done.** SettingsPanel's
  body is windowed over measured rows (a broad search at 2 000 settings went
  from ~430 ms to 16–18 ms; `createMeasuredOffsets`, `createOrderedRows`).
  CodeEditor's full-text textarea past ~10 000 lines waits on Bart's pick in
  `TODO.md`. Presses inside surfaces now reach the
  controls inside (`stopAtSurface` from delegated handlers; never stop a
  surface with a native `on:` listener, package README). A prop a handler
  reads is never an inline ternary over reads (README; it leaks a memo per
  event).
  A future snapshot refresh that adds a component puts
  its id back in `web/pending.json`; port it as the others were (the `.tsx`
  beside its upstream path, export, story, jsdom tests, a look under Forge
  and Overlay, README deviations). Stories below the browser tool's 9375 px full-page screenshot cap
  are easier to see with a Playwright script that scrolls to
  `[data-story="<path>"]`.
- Phase 4 is done (agent-ui `b76da48`; package `0a00917`, `177b950`):
  agent-ui/web takes its tokens, fonts, themes, sheet, rows, switch and bars
  from the package, with swipe-to-dismiss kept app-side (`PullSheet.tsx`).
  Its before/after browser checks and the look differences are in the design
  doc's Phase 4 entry. Still for Bart: whether agent-ui gets a Forge/Overlay
  switch (under Overlay its desktop page is white: Overlay's `--surface-app`
  is transparent, made for a HUD over a viewport), and the open
  CodeEditor/keyboard-ARIA decisions in `TODO.md`.
  **Next: Phase 5** (scale benchmarks: ListView, Tree, Table, Console and
  DragList at 10 000 rows; LineChart, BarChart and ScatterPlot at 10 000
  points; browser-mode vitest benches with recorded baselines).
- For lists and charts: scale checks go in `*.browser.test.tsx` (real
  layout) and assert counts (mounted rows, elements, path commands, painted
  pixels), never durations; time things by hand in a throwaway test and
  record the numbers in the design doc.
- After regenerating the theme CSS, also run `pnpm css-module` (in `web/`):
  `src/generated/css.ts` embeds the sheets and its staleness test fails
  otherwise.
- Web tooling: `cd web && pnpm install && pnpm test` (a `node` project and a
  `browser` project on Playwright Chromium 1259, installed with
  `pnpm exec playwright install chromium`). node/pnpm are at
  `~/.local/share/node-v24.22.3/bin` and `~/.local/share/pnpm` (not on every
  agent's PATH).
- The parity allowlist's 9 entries are Rust-vs-DS drift for Bart to rule on
  some time (design doc, Parity item); nothing blocks on them.
- `crates/lua/src/*` changes in the tree are another agent's, not this task's.

---

# Current task: typography roles (2026-11-20)

For citybuilder's "Slab" theme (a serif display face, tracked caps labels,
tabular numbers), Bart asked to extend gameui until the vocabulary carries it.
The plan, Bart's decisions and the checklist are in
`docs/design/typography-roles.md`; keep its status current as phases land.

- Done: the doc (`308f569`, Codex-reviewed; Antigravity waived by Bart),
  phase 0a roles and the theme's role table (`c2b6bff`), phase 0b figures
  (`654a0b8`, breaking: `TextBlock::figures`), phase 0c block-aware
  centring (`vcentered_block_y` and friends), phase 0d the per-site role
  table (53 roles). Spectral (OFL) is a test-only
  font in `crates/core/tests/fonts/`.
- Next: Phase 1, the chrome scale moves to roles (the doc's role table
  lists each role's callers).
- Literal-size sites (about 100) are Phase 7 (Bart), not Phases 1–2.
- `crates/core/target/` (untracked criterion output from 2026-11-09) is not
  ours; it was left alone.

---

# Current task: retained-mode prototype (2026-11-10)

Bart asked for a retained, signal-driven usage mode for gameui, to compare with
immediate mode on the same scenes. The design, its decisions and the checklist
are in `docs/design/retained-mode.md`: keep that current as phases land.

- Done (local commits, not pushed): Phase 0 `DrawList::append` (`db9af2f`),
  the design doc (`27790c9`), Phase 1a underline snapping `floor(x + 0.5)`
  (`efb2a40`), Phase 1b/1c `DrawList::append_translated` and its oracle
  (`42f424b`), Phase 2 the signal graph in the new `crates/retained` (`ad2298a`),
  `DrawList::difference` (`656d39f`), canonical empty clips in core (Bart's
  choice; `f8613e8`), Phase 3 the tree, layout and cached drawing with its
  frame and layout oracles and a 10,000-row scale check (`ef7865b`), Phase 4
  pointer input (`167ca13`), Phase 5 the comparison (`df318a9` heap bytes,
  `5ec2547` tree bytes, `873233f` the harness, rows and deep scenes, results
  in `bench/ui-compare/README.md` under "Retained mode").
- Waiting on Bart: four pointer choices made while he was away (Decisions in
  the design doc: app-owned hover/press signals, hover on the topmost taker,
  the wheel stopping at the innermost limit, `pressed` = press held); and the
  comparison's findings (design doc Outstanding): the cache shape, text
  shaped twice (measured at the offered width, drawn at its own), builds
  shaping every text in view or not, small lists at about 2.3 KB each.
- Next: Phase 6, the example in a window, unless Bart takes up a finding
  first.
- agent-ui's desktop tests pass against the core clip change (`f8613e8`):
  1,054 passed, 2026-11-10.
- The gameui release waits for a successful gothab deploy (Bart); agent-ui's
  desktop will then need its `wgpu-gameui` requirement moved off the yanked
  1.0.0.

---

# Current task: UI library comparison (2026-11-07)

Bart asked for a performance comparison of gameui against gpui, BUI
(ppmpreetham/BUI, crate `blenderui`, GPL, C core), egui and iced under the same
load. Decisions: CPU frame cost first, real GPU render times eventually; a grid
of N cells at 100 / 1k / 3k / 10k; a separate workspace in `bench/ui-compare/`
(its README has the method and what each number covers); gpui from
`~/Projects/zed` (aeolun fork, fast-forwarded to main `e231594b6b`, 6 Nov).

- Done: `common` (scene, timing, frame check) and harnesses for gameui, egui
  (CPU, and with `egui-wgpu`), iced, gpui (its headless bench platform with the
  real wgpu renderer; zed `e231594b6b`) and BUI (headless, CPU raster). Each
  draws the same scene and checks and saves its frame as a PNG. Three workspaces
  (`.`, `gpui/`, `bui/`); the README has the method, what each number covers, and
  the results table.
- Results (2026-11-07, one run under load, so only large gaps mean anything):
  at 10k cells gameui 9.5 ms, iced 10.5, egui+wgpu 13.5, gpui 103, bui(cpu) 170;
  at 100 to 3k iced and egui are below gameui. gpui is an order of magnitude
  above from 1k cells.
- Also done since: BUI in a real window (`bui --window`, OpenGL, thread CPU
  time) and Rune (`rune/`, headless; about 5 to 6 times gameui's CPU per
  animated frame from 1k cells). Rune's `UI_COMPARE_WINDOW=1` mode is written
  but its numbers are unusable: the desktop was locked with the monitor off,
  and Rune (AutoVsync) then drew one frame per second. Rerun it with the screen
  unlocked and record the table (README, last section).
- The profile of gameui's own cost was followed up and every option on its list
  tried (README, "Where gameui's time goes"): Fx hashers, one-pass glyph quad
  bound, one hash per layout-cache hit, a draw-order grid whose cell is tuned
  to the list (`CellTuner`), shared empty range lists, `TextBlock::content` as
  a shared `TextContent` (breaking), Fx for the font-key lookup. gameui went
  from 2.1 to about 1.25 ms at 3k cells and from 9.5 to about 5.4 to 6 at 10k;
  iced is still 5% to 20% lower, egui higher from 1k cells. Left undone, with
  the reason: bounding a whole text block from its layout size (not exact for
  clipped or partly off-screen blocks; ~7% of the frame is `msdf` at most).
  All committed locally (`f8dc974`..`c1ef0ae`), nothing pushed.
- 2026-11-08: Codex and Antigravity reviewed the renderer; their findings are in
  `TODO.md` ("Performance review follow-ups"). New ui-compare scenes (`one`,
  `scroll`, `churn`, `para`; README "More scenes") for gameui, egui and iced
  (not yet BUI, gpui, Rune); `ui-compare-gameui text` runs only those. On them
  gameui is the slowest of the three (`para` 1.4 ms vs egui 0.13, iced 0.40), so
  the structural TODO items (cull text before layout, retained prepared text)
  are the ones they should be judged on. Done from the review: fill-only
  `build_unit`, compact `GlyphPlacement` (about 3 to 5% on text scenes),
  `draw_box::analytic` fast path (about 1%, within noise); all in `TODO_DONE.md`.
  Then, on Bart's "improve these": glyph culling to the target (`para` 1.4 to
  0.4 ms), no libm `ceil`/`floor`/`round` per glyph, memoised colour/f16
  conversions and font key (`scroll` 1.04 to 0.66, 10k grid 5.7 to 5.0); numbers
  in the README. `churn` (4.8 ms vs egui 2.4) is two thirds cosmic-text's
  `shape`; a faster path (ASCII, one face, no ligature or kerning difference)
  would change shaping behaviour, so it is Bart's call. Remaining cheap items
  are listed first in `TODO.md`.
- Next: rerun everything on a quiet machine (the load average was 20 to 40
  for the last measurements, and Rune's headless numbers moved by 2x at 100
  cells between two runs at different load); GPU timing (timestamp queries,
  gpui in a real window).
- Heads up for other crates that use gameui by path (mesh-forge, agent-ui):
  `TextBlock::content` is now a `TextContent`, not a `String`. `.to_string()`
  where a `String` is needed; reading, `==` against strings and `as_str()` work
  as before.
- The stale `tmp_pack_Tj1MIA` left by a failed fetch is still in
  `~/Projects/zed/.git/objects/pack/`.

# Current task: code editor (2026-10-16)

A source editor widget after Forge's `CodeEditor`, in a new crate `crates/code`
(`wgpu-gameui-code`). Design notes and what's left: `docs/design/code-editor.md`.
Nothing is committed yet.

- Done: the document (rope, selections, undo groups), the editing rules, Tree-sitter
  colouring by the screenful (13 grammars behind features; tree-sitter 0.27 so agent-ui can
  link it), the widget (gutter, band, selection, caret, both-way scrolling, mouse, keys,
  read-only, status strip, frameless option). 118 tests in the crate.
- Outside the crate: core's `SyntaxTheme` (Forge `--syn-*` inks, compiled without the
  `syntax` feature), tree-sitter-highlight 0.25 → 0.27.1, `FocusState::claim_tab`,
  `UiState::clipboard()`. Each has its tests.
- agent-ui's Files tab shows files in it, read-only. Saving exists on the server and in the
  desktop's network client (`Command::SaveFile`), but has no UI yet.
- Next: editing in the Files tab (save key, conflict prompt, refuse files shown in part), then
  the Later list in the design doc.

# Current task: video playback (2026-10-14, updated 2026-10-16)

Bart asked for a video component in pure Rust, with sound. The plan is
`docs/design/video-playback.md`, and its "Implementation status" is the
checklist; read it first.

- Phases 0, 1 and 2 are committed and pushed.
- Phase 3 (sound) is written, not committed (2026-10-16): `convert.rs`
  (wsola, rubato, `mix.rs`), `ring.rs` (rtrb ring, flush by skip count, gain
  ramp, the frame heard at a moment), `device.rs` (cpal, and a fake device
  for tests), `sound.rs` (a sound thread per player, playing segments), and
  `player.rs` (`Options`, volume, mute, `sound_error`, the clock following
  `Sound::hearing`), plus the worker saying how far the sound is known.
  A review's findings are fixed (the design doc's "How phase 3 builds it"
  says how it works now); what's left is in TODO.md "Video phase 3
  follow-ups". New fixture `short_sound.mp4` (made on its own with ffmpeg
  9.0.2; `make.sh` has its block). `cargo test -p wgpu-gameui-media --lib`,
  clippy and fmt pass.
  The real device has only the ignored `plays_on_the_real_sound_device`
  test, not run yet: it beeps on the speakers.
- Phase 4 (widgets) is written, not committed (2026-10-16): core's
  `src/widgets/media/` (`Scrubber`, `PlayButton`, `VideoPlayer`, the
  `MediaSource` trait), `YuvPlanes::borrowed`, the corner and exclamation
  icons, the media crate's `source.rs` (`PlayerSource`, `PictureSink`), and
  the gallery's Media category. Workspace tests, clippy and fmt pass, and
  the gallery renders it (`test_output/widget_gallery/media/`).
  Still open from phase 4: `AudioPlayer`, audio-only files, the windowed
  example.
- agent-ui's Files tab plays videos with it (agent-ui's CURRENT_TASK.md,
  "Video in the Files tab"). A review there added `VideoPlayer::width_for`,
  `min_width` and `FOCUS_IDS`, letter keys from any of the player's keys, and a guard
  against the shortcut key and Alt. One edge case is left in `TODO.md`:
  full screen waiting forever for a window that never resizes.

# Current task: Timeline and viewport gizmos from Forge (2026-10-11)

Bart: "we recently added a timeline component and a bunch of editor gizmos to
the gameui forge design in claude, and we need that for an editor now, so do
you think you could actually build those components into gameui?" Source:
Claude Design project `1f8b3bfd-a399-4bc7-b8e8-210da4ff4326`,
`components/timeline/*` and `components/viewport/*` (fetch with DesignSync
`get_file`).

Bart's decisions (2026-10-11):
- Gizmos take a **3×3 view rotation** (world→view), with a `from_yaw_pitch`
  helper for Forge's convention.
- Timeline shortcuts need letter keys: **add the generic key list**, i.e.
  `KeyState` / `InputState::keys` as designed in `docs/design/menubar.md`
  §4 (Phase 4).
- HUD glass: **no backdrop blur for now**; note a draw-list backdrop
  primitive in TODO.md.
- Timeline track data: **`&mut` edited in place**, the output says what
  changed (for undo).

Plan:
- [x] 1 — foundations: `KeyState` + `InputState::keys` (+
      `Accelerator::matches`); theme tokens for axis tints, accent ring /
      glow, warn soft / banner ink, HUD glass chrome; `Tone::Latch`.
      Also `ContextMenu::with_min_width` / `ContextMenuState::open_above`
      (for HudSelect) and seven Phosphor icons (transport, readout glyphs).
- [x] 2 — viewport: `src/widgets/hud.rs` (`HudBar`/`HudKey`/`HudItem::
      Separator`/`HudSelect` + `HudState`, `hud_glass`), `view_gizmo.rs`
      (`ViewRotation`, `AxisDir`, `ViewGizmo`), `transform_gizmo.rs`
      (`TransformGizmo`, events Start/Drag/End/Cancel, totals since start),
      `viewport_overlays.rs` (`TransformReadout`, `SelectionMarquee`,
      `MeasureLine`, `ViewportStats`). Unit tests in each; gallery has new
      `Viewport` and `Timeline` categories, all ten viewport sections
      rendered and looked at.
- [x] 3 — `Timeline` (`src/widgets/timeline/{mod,model,tests}.rs`, 36
      tests), `TimelineChrome` + `StyleKey::WarnRule`; gallery section with
      seven cells, rendered and looked at (also under aldermoor-hearth).
- [x] 4 — TODO.md follow-ups section (backdrop blur, rename-field font,
      overlapping marker labels, Forge graph category), TODO_DONE.md section
      "2026-10-11 — Timeline and viewport gizmos". `cargo build
      --all-targets` warning-free, `cargo test --lib` 1741 passed,
      designer 14 passed, gallery 85 of 91. Remaining fmt diffs and the
      clippy warning are in the parallel agent's `src/render/textures.rs`,
      `src/render/ui_renderer.rs`, `tests/external_sprite.rs` — left alone.
- [x] Commit — 85e741f, rebased onto upstream's focus and chart work
      (2026-10-14).

---

# Also open: SDF lines (anti-aliased strokes)

Bart asked (2026-10-08) to implement `docs/design/sdf-lines.md`. That doc's
"Implementation status" is the checklist; this section is how to resume.

## Where it stands

Phases 0-3 and the caller migration (5) are done and pass. Read the design
doc's status and "Known limitation" first.

- **Code.** `src/widgets/stroke.rs` (`Stroke`, `Cap`, `Join`, `Dash`, the
  CPU builder `build_segments`), analytic kind 3 in `src/render/ui.wgsl`
  (`shade_segment` and helpers), `DrawList::{line, stroke_line,
  stroke_polyline, stroke_closed}`, `Uniforms.view` (the fragment stage needs
  the exact screen-to-world mapping, so neighbouring segments agree on every
  corner pixel). `polyline` is gone.
- **Tests.** Unit tests in `stroke.rs` and `draw_list.rs`;
  `tests/strokes.rs` (GPU); `tests/stroke_browser_parity.rs` against
  `fixtures/browser/sdf-lines/` (README there says how to re-capture; any
  Playwright works, set `NODE_PATH`). Run the GPU tests with
  `cargo test --features headless --test strokes --test stroke_browser_parity -- --ignored`.
- **Checked on 2026-10-08:** lib tests (1651), both GPU suites, clippy
  (`--all-targets`, with `--all-features` and with `--no-default-features`)
  and fmt. The widget gallery was compared with HEAD: 16 images changed, all
  line-drawn (curve editor, line sample, spinner, pager arrows, placeholder,
  combo chevron, menu tick), and they look right.
- **agent-ui** (`crates/desktop/src/transcript_cards.rs`): card, panel and
  tile outlines are one `stroke_closed` (`edge_box`). Needs this gameui.

## Next

1. **Phase 4, arcs.** Decided 2026-10-08 (recommended, Bart said OK): an
   analytic **arc kind** in the same stream (full affine, reusing the segments' caps, dashes,
   coverage and clip), not angles on the ring instance. Covers `stroked_arc`
   and transformed `circle_outline`. Under uneven scale, measure in the arc's
   space and correct to screen pixels as segments do. Add Chromium cases (SVG
   `path` arcs) and GPU tests like the segments'. Moving circles themselves
   into the stream (open question 6) is a separate step afterwards, with
   before/after checks.
2. **Benchmarks.** Run `strokes_build` / `strokes_render` (and the
   `primitives_*` groups) on a quiet machine and record them in the design
   doc; on 2026-10-08 the load was too high for render timings to mean
   anything (recording was ~80-90 ns a line on both old and new).
3. Optional: the combo box chevron's mitred tip reaches a pixel lower than
   before; round joins would match the Phosphor carets. Bart hasn't decided.
4. Follow-ups are in TODO.md "SDF lines follow-ups".

## How to compare the gallery with HEAD

Export HEAD with `git checkout-index` into /tmp/gameui_head (no worktree),
run its gallery with `CARGO_TARGET_DIR=/tmp/gameui_head/target`, then
`magick compare -metric AE` per image; build side-by-sides with `+repage`
(the PNGs carry page geometry, so `+append` otherwise shows one image).

---

# Also open: theme designer and presets (2026-10-05)

Bart: "make something like a theme designer that will allow us to configure
the styling of gameui, and potentially export it to be used as a completely
different preset", with live preview. Design and Bart's decisions:
`docs/design/theme-designer.md`.

- [x] Phase 1 — library: `StyleKey` names + complete list, OKLCH inverse,
      `ChromeTheme` visitors, `ThemeSeeds`/`ThemePreset`/`resolve`, TOML
      behind feature `preset`.
- [x] Phase 2 — gallery honours `GAMEUI_PRESET`.
- [x] Phase 3 — `designer/` workspace crate (`gameui-designer`). Forge
      chrome; Seeds dock (left), Tokens dock with filter + colour/number
      override editor (right), proof page in the viewport. File menu
      New/Open/Save/Save as/Quit with discard confirmation; Preset menu
      resets seeds / clears overrides. `--capture out.png [--size WxH]
      [--select token]` renders headlessly (captures land in
      `test_output/designer/`). 14 tests incl. pointer-driven ones (slider
      drag, filter + hex override) that locate widgets by debug scope.
- [ ] Phase 4 — the gaps listed in the design doc. The designer makes them
      visible: e.g. slider knob and prompt-dialog error ink are hard-coded.
- [ ] Not yet: the full gallery inside the designer (design doc gap 8);
      three primaries (gap 6); chrome overrides (gap 7).

The Slug A/B experiment is off main (parked on `exp/slug`). Its 2026-10-05
work (the GPU path, `slug_compare`, `tests/slug_render.rs` and
`docs/design/slug-experiment.md`, awaiting Bart's verdict) is in commit
`d7dc71f`, not on main.

---

# Also open: build the Forge components the gallery is still missing

The unfinished Slug text-rendering A/B experiment (2026-10-02) is parked on
the `exp/slug` branch, off main since 2026-10-08; its progress notes are
there.

Bart asked (2026-09-26): "pull the currently missing things from designsync
and build those components". Source of truth is the Forge Design System in
Claude Design (project `1f8b3bfd-a399-4bc7-b8e8-210da4ff4326`): each
component has `components/<group>/<Name>.jsx`, `.prompt.md` and `.d.ts`.
Fetch them with the DesignSync tool (`get_file`).

The previous task (Forge-style gallery) is done; its notes are in git
history (`git log -- CURRENT_TASK.md`).

## Missing (23 of 77, from `test_output/widget_gallery/index.html`)

Batches, smallest first; one commit per batch:

- [x] A — small: CountBubble, DropZone, FieldLabel, StatusIcon, Placeholder,
      Panel (reworked to Forge), DockSection (gallery section only).
      Notes in TODO_DONE.md "Missing Forge components, batch A".
- [x] B — dialogs: Modal, AlertDialog, ConfirmDialog, PromptDialog, Sheet.
      Notes in TODO_DONE.md "Missing Forge components, batch B". Coverage is
      66 of 77.
- [x] C — DragList. Notes in TODO_DONE.md "Missing Forge components, batch C".
      Coverage 67 of 77.
- [x] D — inspector: PropertyRow, PropertyGroup, FileField, Inspector.
      Notes in TODO_DONE.md "Missing Forge components, batch D". Coverage 71
      of 77. Open question for Bart: Forge hides the Inspector body's
      scrollbar (`scrollbarWidth: none`); ours shows the thin overlay
      thumb, since `ScrollView` has no hidden-bar mode.
      Bart's decisions (2026-09-26):
      - Inspector body: a closure gets a vertical cursor
        (`body.take(h) -> Rect`); the body's height is measured while
        drawing and feeds the scroll (one frame of lag on the clamp is ok).
      - Slider/Checkbox "mixed" look: not in this batch — TODO item.
        PropertyRow and FileField have their own mixed state.
      - Ungate `IconKey`: only `IconKey::new(PhosphorIcon)` stays behind
        `phosphor-icons`; `IconKey::glyph` works everywhere.
      - PropertyRow matches Forge: scrub the label or step ▴▾, no typing.
- [ ] E — mobile: AppBar, TabBar
- [ ] F — CommandPalette
- [ ] G — Console
- [ ] H — SettingRow, SettingsPanel (overlap with the existing
      `SettingsForm` in `src/widgets/settings.rs` — ask Bart how to
      reconcile before building)

## Notes

- **Gallery pages.** The canvas is too tall for one texture, so the
  gallery renders pages of at most `PAGE_MAX` (4096) rows through
  `UiRenderer::set_view_origin`, split between sections. A section taller
  than a page fails the test with a clear message. Bart: no full-canvas
  image is wanted, only the section and cell images and the index page.
- **Debug-report check per batch.** Compare the gallery's problem list
  with the previous commit's. Export that commit's tree into /tmp with
  `git show <rev>:<path>` for every file of `git ls-tree -r --name-only
  <rev>` (no `git archive`/`worktree`: not on the git allowlist), run its
  gallery with `CARGO_TARGET_DIR=/tmp/gameui-head-target`, and diff
  `code name` pairs from `test_output/widget_gallery.debug.json`, sorted,
  with `#<digits>` normalised to `#N`. After batch B the list equals
  3cbe69e's (113 problems). After batch C it is that list minus 13 false
  `sibling_overlap`s between layers and the base (101 problems); a copy
  of the batch B list is `/tmp/probs-b.txt` while it lasts. Batch D adds
  nothing: still the same 101 (`/tmp/probs-c.txt`).
- **Scrolled content and the pointer.** `ScrollView::begin` translates
  drawing, not input. A widget that scrolls other widgets must hand them
  the pointer moved by the offset (and consumed outside the viewport):
  `DrawContext::reborrow_with_input`, as `Inspector::draw_body` does.
- **Eyeball small text closely.** The PropertyGroup "…" bug only showed at
  some x positions; zoom crops with `convert <png> -crop WxH+X+Y -scale
  600% /tmp/crop.png` catch what the full section image hides.
- Widgets whose ghost/popup floats over other content draw it on a layer
  after the base pass (the gallery does this for DragList's ghost), so the
  debug report sees it stacked, not as a sibling.
- Raised surfaces (Sheet, Toast) declare their shadow in their debug scope
  via `BoxShadow::ink_rect`; gallery cells for free-standing sheets reserve
  the shadow's room (`sheet_cell`) so it doesn't fall on neighbours.
  Bart (2026-09-26): keep that empty room — accurate warnings are worth
  the extra space. Don't pack shadowed cells tight.

## UTF-8 retained editor crash fix (agent-ui follow-up)

External buffer replacement previously kept any cursor byte offset below the new
length, even inside a multibyte character. Subsequent typing panicked in
`String::insert_str`. Added `TextInput::set_value`, which reuses the value buffer,
clamps/snaps the caret backward to a UTF-8 boundary (at most three bytes), and
clears old selection, drag anchor/unit, and sticky navigation column. The shared
UiContext retained-field path now uses it. Replacement remains O(new text bytes),
with no added full-text scan or per-character allocation.

Regression tests cover 2/3/4-byte characters, valid boundaries, shortening, empty
replacement, stale drag state, and subsequent editing in text/password/textarea
fields. Added a Unicode replacement-and-typing gallery cell. Gameui lib tests
(1671 passed, 14 ignored), strict all-target Clippy, gallery render, desktop lib
(188 passed, 5 ignored), and touched-file formatting passed. Workspace formatting
reported concurrent unrelated view_gizmo/gallery edits; those were not reformatted.
No service actions or commits. Vulkan's secondary unwind panic remains outside
this gameui editor fix.
