# wgpu-gameui — contributor notes

Custom wgpu-based immediate-mode-ish game UI library. Widgets draw into a
`DrawList`, take `&InputState`/`&Theme`, and keep no internal frame state —
persistent state (scroll offset, drag ownership, focus) is **caller-owned** and
passed in by `&mut`. The public API surface is re-exported from `src/lib.rs`.

## Repository layout

A Cargo workspace; run cargo from the repo root.

- `crates/core` is the library, published as `wgpu-gameui`.
- `crates/media` (`wgpu-gameui-media`) is video and audio playback, in progress
  (`docs/design/video-playback.md`). It holds what core leaves out on purpose:
  threads, decoding and the audio device.

Paths in this file, `TODO.md` and the design docs (`src/…`, `tests/…`,
`examples/…`, `assets/…`, `test_output/…`) are relative to `crates/core`
unless they name another crate. Tests and examples run with `crates/core` as
their working directory, so their output lands in `crates/core/test_output/`.

`TODO.md` is the working 1.0 backlog (P0/P1/P2) — open items only. As an item
lands, move it to `TODO_DONE.md` with a short note describing the API that
closed it; `TODO_DONE.md` is the record of everything shipped, and nothing in
it is still work.

## When you add or change a widget

A widget isn't done until **all** of these are true — treat it as the checklist:

1. **Module + export.** New file under `src/widgets/`, wired in
   `src/widgets/mod.rs` (`mod foo;` + `pub use foo::Foo;`). Crate-root
   re-export via `pub use widgets::*` makes it reachable as `wgpu_gameui::Foo`.
2. **Unit tests.** Cover the geometry/state logic with headless tests against a
   `DrawList` (inspect `list.icons` / `list.vertices`) — no GPU needed. Respect
   `InputState::mouse_consumed` for anything clickable (layer capture).
3. **Widget gallery.** Add a section to the file for its area in
   `tests/widget_gallery/` (or to `main.rs`) so the widget is visible in the
   rendered gallery. This is mandatory, not optional — the
   gallery is how we eyeball every widget and catch layout/visual regressions.
   The gallery is organized like the Forge design system: one section per
   component, filed under a category.
   ```rust
   flow.section(list, Category::Forms, "Switch", "on / off, labeled");
   let r = flow.cell(list, "Off", 80.0, 16.0); // then draw into `r`
   ```
   Use the Forge component name when Forge has the component (the list is
   `forge/manifest.json`, generated from the Forge DS snapshot; see
   `forge/README.md`), so the section claims that component and it counts as
   covered on the index page and in `coverage.json`. A section that also
   shows other Forge components claims them with `flow.claim("<category>/<Name>")`.
   Our own widgets go in the closest Forge category (the index marks
   them "not in Forge"); text and icons go in `Foundations`, rendering and
   layout machinery in `Engine`. Each (category, component) pair may appear
   only once — add cells to the existing section instead of a second one.
   Render and *look at the result*:
   ```
   DISPLAY=:0 cargo test --test widget_gallery -- --ignored --nocapture
   ```
   It renders in both built-in themes, Overlay and Forge. For each `<theme>`
   (`overlay`, `forge`) it writes one PNG per section to
   `crates/core/test_output/widget_gallery/<theme>/<category>/<Component>.png`, one per labeled
   cell to `crates/core/test_output/widget_gallery/<theme>/<category>/<Component>/`, and
   `crates/core/test_output/widget_gallery/index.html` browses them (filter, zoom, a
   switch between the themes or both side by side — `T` flips — and which
   Forge components are still missing). A full run also writes
   `crates/core/test_output/widget_gallery/coverage.json`, which
   `web/scripts/coverage.ts` sets beside the web gallery's coverage. Open your section's PNG in both
   themes and look at it. Rendering has already caught real bugs
   (e.g. a too-large default padding that shrank an icon to a speck) that the
   unit tests passed straight through — so don't skip the eyeball pass.
4. **TODO.md.** Move the item to `TODO_DONE.md`, checked off, with a note of
   the resulting API.

## Built-in themes

`Theme::default()` is **Overlay** (`src/theme/overlay.rs`): neutral smoked
glass with one accent per title (`Theme::overlay_with_accent`), for games.
`Theme::forge()` is the Forge tool chrome, the template presets re-skin; tests
that assert Forge's values or Forge-sized geometry build it explicitly. The
gallery renders in both.

## Theme presets and the designer

A `ThemePreset` (`src/preset.rs`) is a few seeds that re-skin Forge plus
per-token overrides; `resolve()` builds the `Theme`, and the `preset` feature
reads and writes it as TOML. Design and open gaps:
`docs/design/theme-designer.md`. The designer is the `designer/` workspace
member:

```
cargo run -p gameui-designer -- presets/aldermoor-hearth.toml
```

To look at the designer without a window (or to check a change to it), render
it headlessly: `cargo run -p gameui-designer -- <preset> --capture
test_output/designer/out.png [--size 1440x900] [--select accent]`. The
designer's own chrome stays Forge; only the preview and swatches use the
preset.

Render the gallery in a preset with
`GAMEUI_PRESET=<file> cargo test --features preset --test widget_gallery -- --ignored`;
it renders the preset and Forge, the template it re-skins, into
`test_output/widget_gallery-<file stem>/`, under `preset/` and `forge/`.
A colour a widget hard-codes instead of reading from the theme shows up there
unchanged — that is a bug to fix by moving it into `Theme`.

## Conventions

- **Caller-owned state.** Don't stash mutable widget state in globals or
  thread-locals; take it by `&mut` (see `ScrollState`, `DragCapture`). The one
  façade that holds state is `UiContext` (the Teardown-verb layer).
- **Dual sprite sources.** Image-bearing widgets accept both a pre-resolved
  `SpriteId` (supports tint + UV crop) and a string key resolved by name at
  render time (no tint/crop). See `Image` / `Checkbox`.
- **Keys are Pressables.** Anything clicked like a key (`Button`, `IconKey`,
  an image button) is a `Pressable` with content drawn in its closure; the
  pressable owns hover/press/focus, the material, and the disabled fade.
  Build new keys on it instead of repeating the hit testing.
- **Theme-relative sizing.** Derive paddings/sizes from `Theme` fields rather
  than hard-coding pixels, so DPI scaling and re-theming work.
- **Rect-native draw entry points.** Prefer `draw(rect, ...)` taking a
  layout-computed `Rect`; `Rect::contains` is edge-exclusive.
- **Draw repeated shapes as instances.** Something drawn many times in the
  same shape (a glyph, an icon, a rounded rect, a sprite, a panel) is one
  record per copy, drawn as an instance of the shared unit quad
  (`QUAD_VERTS` / `QUAD_INDICES` in `src/render/ui_renderer.rs`). The record
  holds only what differs between copies, and the vertex shader builds the
  corners. Don't emit per-vertex copies that repeat the same colour, clip or
  effect: they multiply the bytes uploaded every frame. A new pipeline
  follows `IconInstance` or `MsdfInstance`.

## Build / test

```
cargo build --all-targets      # must be warning-clean
cargo test --lib               # all widget/layout/text unit tests
cargo clippy -p wgpu-gameui --no-default-features --all-targets -- -D warnings
                               # tests needing a feature are gated on it
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
                               # no broken or private intra-doc links
```

A type's usage docs go on the type, not in its module's `//!` docs: most modules are
private (their items are re-exported from the crate root), so module docs are never
shown to users and rustdoc doesn't check their links.

The tracked pre-commit hook rejects unformatted Rust. Enable it once per clone:

```
git config core.hooksPath .githooks
```

## Releasing

Releases are automated by [just-release](https://github.com/serialexp/just-release)
and driven entirely by conventional commit messages — so **the commit subject is
the release note**. `feat:` bumps the minor, `fix:`/`perf:` the patch, a `!` or a
`BREAKING CHANGE:` footer the major; `chore:`/`docs:`/`test:` release nothing.

The flow, both halves triggered by pushes to `main`:

1. `.github/workflows/release.yml` — on every non-release push, opens (or
   updates) a **release PR** on a `release/YYYY-MM-DD` branch carrying the
   changelog, the workspace version rewritten in the root `Cargo.toml`
   (`[workspace.package]`, shared by every crate), and a `release: X.Y.Z` commit.
   Nothing is published; the PR is the review point.
2. `.github/workflows/publish.yml` — when that PR merges, builds and runs
   `cargo test --lib`, then runs `cargo publish` and cuts the GitHub release and
   `vX.Y.Z` tag.

Preview what the next release would be, at any time, without changing anything:

```
npx just-release               # dry-run unless CI=1 is set
```

Three things to know:

- **We are on 0.x.** 1.0.0 was published too early and is yanked; releases
  continue from 0.6.0. On 0.x just-release (≥ 0.19) bumps the *minor* for a
  breaking change (`feat!` → 0.7.0), so `!` / `BREAKING CHANGE:` are safe to
  use honestly. Going to 1.0.0 is a deliberate `Release-As: 1.0.0`, never a
  side effect.
- **A prerelease cycle** starts from the *Release* workflow's manual
  `workflow_dispatch` run with `prerelease: alpha` (or `beta`/`rc`). Once a
  version carries a prerelease segment every run just increments the counter;
  `Release-As: stable` in a commit footer graduates it, and `Release-As: 1.0.0`
  pins an exact version.
- **The crates.io token comes from the org-level `CARGO_TOKEN` secret**, passed
  to the publish step as `CARGO_REGISTRY_TOKEN` (the name cargo reads). If that
  env var is ever missing, just-release *skips* crates.io publishing rather than
  failing — the release would tag and changelog without shipping the crate.
