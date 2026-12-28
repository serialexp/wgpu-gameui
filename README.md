# wgpu-gameui

A custom, wgpu-based immediate-mode game UI library. Originally extracted from a
city builder game and built to replace egui in contexts where UI *aesthetics*
matter — polished chrome, MSDF text with outlines/shadows/glow, nine-slice
framing, per-subtree styling, and a Teardown-style immediate-mode verb API.

- **Render-only.** No windowing, audio, or device I/O — the app owns the event
  loop and fills a plain `InputState` struct. Renders through a single
  `UiRenderer::render` call into a wgpu `TextureView`. Video and audio
  playback, which need threads and an audio device, are a separate crate in
  this repository (`crates/media`, in progress).
- **Immediate-mode.** Build a `DrawList` per frame from widget calls; nothing
  is retained across frames except the caller-owned state structs (`UiState`,
  `ScrollState`, `FocusState`, `DragCapture`, …).
- **MSDF text.** Glyphs are rendered through a custom multi-channel signed
  distance field atlas (via `fdsm`), so text supports outlines, shadows, and
  glow at any zoom without re-rasterizing. Shaping is cosmic-text. Edges are
  corrected for the text's colour, as DirectWrite and gpui do, so light text
  on a dark background is as heavy as dark text on a light one
  (`UiRenderer::set_text_contrast`, on by default).
- **Dual API.** Draw raw widgets against a `DrawContext` for full control, or
  use the `UiContext` / `Frame` façade for auto-advancing, stateful verbs
  (`text_button`, `slider`, `text_input`, …) — the Teardown port target.
- **Inspectable.** Ask a finished frame what it actually drew: `DebugReport`
  dumps a named tree of world-space boxes plus the things that look wrong with
  them (off-screen, overflowing its container, clipped away, misaligned), as
  text or JSON, with `assert_clean()` to guard a layout in a test. See
  [Debugging & layout inspection](#debugging--layout-inspection).
- **GPU-native chrome.** Fixed-size `QuadStyle` and `BoxShadow` values render
  composable gradients, unequal rounded borders, structural edge lines, and
  CSS-compatible inset/outset shadows. `SurfacePainter` supplies the standard
  shadow → background → content → border/line ordering. Stripe fills
  (`DrawList::stripes`, behind `hatch`, `dashed_hline` and
  `dashed_rect_outline`) are one shaded record however many lines they draw.
  Lines are anti-aliased strokes (`line`, `stroke_line`, `stroke_polyline`,
  `stroke_closed` with a `Stroke`): SVG's caps, joins, miter limit and dashes,
  one record a segment, each pixel painted once at a corner, and whole-pixel
  axis-aligned lines kept crisp. Chrome, shadows, stripes and strokes share one
  ordered tagged GPU instance stream, so arbitrary alternation remains one
  upload and one draw; `RenderStats` exposes batching, upload, draw-call, and
  buffer-growth counters.

Dual-licensed MIT OR Apache-2.0.

---

## Quickstart

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
wgpu-gameui = "0.7"
```

The default features bundle IBM Plex Sans as the deterministic UI default,
IBM Plex Mono as its technical companion, and the Phosphor icon font. Disable
them to slim the binary:

```toml
wgpu-gameui = { version = "0.1", default-features = false }
```

### Minimal render loop

The library is windowing-agnostic. You bring the event loop (e.g. `winit`) and
wgpu surface; the UI side is three steps per frame:

```rust,ignore
use wgpu_gameui::{DrawList, InputState, Theme, UiRenderer, KeyboardNav, UiState, Frame};

// --- 1. Setup (once) -------------------------------------------------
let font_system = wgpu_gameui::shared_font_system();
let mut ui_renderer = UiRenderer::new(&device, &queue, surface_format, font_system);
let theme = Theme::default();

// --- 2. Per-frame state (owned by the app, persists across frames) ---
let mut ui_state = UiState::new();
let mut input = InputState::default();

// --- 3. Frame loop ---------------------------------------------------
// Fill `input` from your window events (mouse, keyboard, wheel, text), then:
let mut list = DrawList::with_font_system(wgpu_gameui::shared_font_system());

Frame::new(&mut ui_state, &mut input, &theme, &KeyboardNav)
    .dt(0.016) // frame delta for hover/press easing
    .run(&mut list, |ui| {
        if ui.text_button("Play", Some(120.0), None) {
            // start the game
        }
        let mut name = String::from("Player");
        ui.text_input(0, &mut name, "name…", Some(200.0));
    });

// Render the DrawList. `begin_frame` opens the frame — one submission = one
// frame; it resets the renderer's per-frame GPU scratch so multiple passes
// rendered into one encoder can't overwrite each other's buffers.
let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
ui_renderer.begin_frame();
ui_renderer.render(&device, &queue, &mut encoder, &view, (width, height), scale, &list);
queue.submit(Some(encoder.finish()));

// Clear per-frame input edges after all surfaces/layers are done:
input.end_frame();
```

Run the full interactive example (window + mouse + keyboard + dropdowns +
modals + scroll views + text inputs):

```
cargo run --example hello_ui
```

---

## Widget gallery

| Widget | Façade verb (`UiContext`) | Raw widget |
|---|---|---|
| Button | `text_button(label, w, h) -> bool` | `Button::draw(rect, ctx)` |
| Checkbox | `checkbox(label, checked) -> bool` | `Checkbox::draw(checked, label, rect, ctx)` |
| Slider | `slider(id, value, min, max, w) -> f32` | `Slider::draw(value, id, capture, rect, ctx)` |
| Radio group | `radio_group(options, selected) -> usize` | `RadioGroup::draw(selected, rect, ctx)` |
| Text input | `text_input(id, buf, placeholder, w) -> bool` | `TextInput::draw(id, ctx)` |
| Password input | `password_input(id, buf, placeholder, w)` | `TextInput::password()` |
| Text area | `text_area(id, buf, placeholder, w, rows)` | `TextInput::with_multiline(true)` |
| Syntax editor (`syntax-highlighting`) | `text_area_syntax(id, buf, placeholder, w, rows, syntax)` | `TextInput::with_syntax_highlighting(...)` |
| Number input | `number_input(id, val, min, max, step, dec, w)` | `NumberInput::draw(val, id, ti, rect, ctx)` |
| Dropdown | `dropdown(id, options, selected, w)` | `Dropdown::draw(ctx)` + `DropdownState` |
| Tree | `tree_node` / `tree_leaf` / `tree_pop` | `TreeNode::draw(rect, ctx)` |
| Tabs | `tabs(labels, active) -> Option<usize>` | `Tabs::draw(rect, list, style, input)` |
| Scroll view | `scroll_begin(w, h) -> Rect` / `scroll_end()` | `ScrollView::draw(state, list, style, input, closure)` |
| Enabled/disabled subtree | `enabled_scope(enabled, \|ui\|)` / `disabled_scope(\|ui\|)` | *(scope verb — gray-tint + input-disable a block)* |
| List | *(raw widget)* | `List::draw(rect, count, state, list, style, input, closure)` |
| Table | *(raw widget)* | `Table::draw(rect, rows, scroll, list, style, input)` |
| Panel | `panel(w, h)` | `Panel::new().title(..).draw(rect, list, style) -> Rect` |
| Group | `group_begin(title, w, h) -> Rect` | `Group::draw(rect, list, style) -> Rect` |
| Separator | `separator()` | `Separator::draw(rect, list, style)` |
| Progress bar | `progress_bar(value, w)` | `ProgressBar::draw(rect, list, style)` |
| Banner | `banner(severity, message, w)` | `Banner::draw(rect, list, style)` |
| Color picker | `color_picker(id, hsva, w)` | `ColorPicker::draw(hsva, id, capture, rect, ctx)` |
| Drag handle | `drag_handle(id, w, h)` | `DragHandle::draw(rect, id, capture, ctx)` |
| Pressable (any key; an image button is an `Image` in one) | `pressable(key, w, h, \|key, ctx\| ...)` | `Pressable::draw(rect, ctx, \|key, ctx\| ...)` |
| Image | `image_box(sprite, w, h)` | `Image::draw(rect, list)` |
| Icon | *(draw primitive)* | `DrawList::icon` / `Icon` widget |
| Hit zone | `hit_zone(w, h)` / `hit_zone_at(rect)` | `HitZone::test(rect, input)` |
| Toast | *(state on `UiState::toasts`)* | `ToastStack::push` / `tick` / `draw` |
| Tooltip | *(state on `UiState::tooltips`)* | `TooltipLayer::hover_zone` / `tick` / `draw` |

With `syntax-lua`, `SyntaxHighlighting::lua(SyntaxTheme::default())` configures
Lua highlighting for keywords, functions, literals, strings, comments, and
operators. Retained text editors cache source-backed byte ranges and only rerun
Tree-sitter after source or theme changes; normal frames reuse the cached ranges
and preserve the exact editable string. Other grammars can use
`SyntaxHighlighting::new(HighlightConfiguration, SyntaxTheme)` with the generic
`syntax-highlighting` feature.

> **List and Table** stay raw widgets (no façade verb) because their
> closure-based row/cell APIs don't fit the simple auto-advance verb model.

A headless render of the full widget set is checked into the test suite. It is
organized like the Forge design system: one section per component, grouped by
category (forms, keys, layout, data, feedback, …, plus `foundations` and
`engine` for text, icons and rendering machinery).

```
DISPLAY=:0 cargo test --test widget_gallery -- --ignored --nocapture
# renders in both built-in themes; for each <theme> (overlay, forge) writes
#        crates/core/test_output/widget_gallery/<theme>/<category>/<Component>.png (one per component)
#      + crates/core/test_output/widget_gallery/<theme>/<category>/<Component>/*.png (one per labeled preview)
#      + crates/core/test_output/widget_gallery/<theme>.debug.{txt,json} (the layout dump)
#    and crates/core/test_output/widget_gallery/index.html (browse them all, switch themes, see Forge coverage)
```

---

## Architecture

### Three layers of API

```
┌──────────────────────────────────────────────────────┐
│  Frame::run (closure-scoped begin/end_frame bracket) │  ← easiest
├──────────────────────────────────────────────────────┤
│  UiContext verbs (text_button, slider, text_input…)  │  ← façade
├──────────────────────────────────────────────────────┤
│  Raw widgets (Button::draw, Slider::draw, …)         │  ← full control
│  + DrawList primitives (quad, rounded_rect, line, …)  │
└──────────────────────────────────────────────────────┘
```

- **`DrawList`** is the pure data layer: a CPU-side command list of quads,
  rounded rects, lines, circles, icons, nine-slices, and text blocks. It owns
  the transform stack, tint stack, clip stack, and (when used) debug scopes.
  No GPU state.
- **`DrawContext`** bundles a `&mut DrawList` with `&mut FocusState`,
  `&Theme`, `&InputState`, and screen dimensions, plus optional seams for
  animation (`with_animations`) and cursor requests (`with_cursor`). Raw
  widgets take this.
- **`UiContext`** is a thin borrow over a `DrawList` (in interactive mode,
  also `&InputState` + `&mut UiState` + `&Theme`) that adds Teardown-style
  verbs: `push`/`pop`, `translate`/`rotate`/`scale`, `align`/`center`,
  `color`/`color_filter`, `place_rect`, and the auto-advancing widget verbs.
- **`Frame`** is the closure-scoped entry point: it runs `begin_frame` /
  `end_frame` around your build closure so the pair can't be forgotten or
  mis-ordered, and `UiContext` is dropped (firing push/pop balance checks)
  before `end_frame`.

### Rendering pipeline

`UiRenderer` owns the wgpu pipelines, a dynamic sprite atlas, a nine-slice
metadata table, and the MSDF glyph atlas. `render(&DrawList)` keeps submission
order wherever it shows: a later widget paints completely over an earlier
overlapping one. Draws that can't touch the same pixel may be regrouped, so a
screen of buttons draws every box in one call and every label in another
(`docs/design/draw-call-batching.md`); `RenderStats` reports the `batches` and
`draw_calls` that came of it.

`render_layers(&LayerStack)` renders each ordered list in layer order, so outer
popup/modal/tooltip ordering remains explicit. Direct mutation of `DrawList`'s
public payload vectors cannot record submission order; a wholly unrecorded list
retains the legacy fixed-pass compatibility path. Prefer the drawing methods for
new code. The renderer never samples its own framebuffer; `blur_backdrop` takes
an app-provided scene texture for frosted-glass effects.

One frame equals one submission: call `begin_frame()` before the first render
call whose passes are submitted together. `Queue::write_buffer` only takes
effect at the next `queue.submit` — before any recorded pass runs — so every
pass in a submission must own its own buffer bytes; `begin_frame` is what makes
those byte ranges reusable between frames. Forgetting it shows up as per-frame
buffer reallocations (which trip the sustained-render-pressure warning), never
as silently corrupted geometry.

### Image & atlas lifecycle

Images load four ways: `load_image_file` / `load_image_bytes` (decode PNG/JPEG),
`load_image_rgba8` (already-decoded pixels — skips the decode round-trip, for apps
that hold raw buffers like rendered notification icons), and the out-of-band
`load_sprite_rgba8`. The first three are keyed and cached, so `has_image` /
`image_size` / `unload_image` see them. `SpriteId`s are stable until unloaded.

Each load says where the pixels go (`Placement`):

- `Placement::Own` — a texture of the image's own, up to the GPU's largest
  texture (`max_texture_size()`). Unloading frees it at once. Right for large
  or one-off images (a photo, a full-window preview). The raw loaders take
  their pixels as `impl Into<Cow<[u8]>>`: hand over a `Vec<u8>` and a large
  image moves in rather than being copied.
- `Placement::Atlas(id)` — packed into a shared atlas made with
  `create_atlas(max_size)`, which grows on demand (1024 → 2048 → …) up to the
  size you chose. Consecutive draws from one atlas are a single draw call, so
  use one for many small images drawn together (icons, thumbnails). A full atlas
  refuses further images (`SpriteError::AtlasFull`) instead of growing past its
  maximum. An atlas left with no images lets its texture go.

Sharing is opt-in, and the renderer tells you when you need it: a frame with
`SMALL_TEXTURE_BATCHES_WARN` or more draw calls of small images (at most
`SMALL_SPRITE_EDGE` px a side) in textures of their own shows up in
`RenderStats::small_texture_batches` and its warnings, and when it persists,
the sustained-render-pressure log names a few of the images.

`unload_image` frees an atlas slot immediately (its pixels are reclaimed and the
slot recycled); shelf *fragmentation* left by churn is reclaimed by
`compact_atlas(id)`, which a long-running app should call periodically (gate on
`atlas_size(id)` approaching its maximum), or when a load says the atlas is
full. It repacks tallest first; should the repacked images not fit (shelf
packing is no perfect fit), it returns `false` and leaves the atlas as it was.

### Pictures that change

A picture that changes every frame (a video, a live preview) keeps one sprite:
`update_sprite_rgba8(sprite, pixels)` writes new pixels into the texture it has,
at the next render, so its `SpriteId` stays the same and no texture is created
or freed. Only a sprite with a texture of its own can be updated, and only at
its own size; an atlas sprite refuses (`SpriteError::InAtlas`).
`RenderStats::textures_created` counts the textures made, so a test can check
that an update made none.

Video decoders give frames as YUV 4:2:0: brightness at full size and two colour
planes at half size. `create_yuv_sprite(name, width, height, planes, colour)`
keeps them as they are and converts to colour in the shader, and
`update_yuv_sprite` replaces them. `YuvColour` says how: the matrix
(`YuvMatrix::Bt601` or `Bt709`) and the range of codes (`YuvRange::Limited` or
`Full`); `YuvColour::assumed_for(width, height)` gives what players assume when
a stream doesn't say. `YuvPlanes` takes each plane's row stride, so a decoder's
padded rows go up without a copy (`YuvPlanes::packed` when there is no
padding). A YUV sprite draws with `DrawList::image` and its siblings like any
other (fit, crop, tint, clip, tiling), but not as a nine-slice.
`unload_sprite` frees a sprite however it was loaded.

### Full screen

Like the browser's `requestFullscreen()`: a widget asks for the screen with
`UiContext::request_fullscreen(id)` (or `UiState::fullscreen.request(id)`), and
draws itself over everything at the window's size while `owns_fullscreen(id)`
says so. The frame's `UiFrameResult::fullscreen` asks the app to change the
window, the way it applies the cursor: `Some(true)` to enter, `Some(false)` to
leave. Escape reaching the owner ends it (a dropdown, menu or modal open over
it takes the key first), as does `exit_fullscreen()` or the owner not being
drawn. Report the window's full-screen state every frame with
`UiState::fullscreen.set_window_fullscreen(on)` (on a resize alone isn't enough:
a window already the screen's size changes without one); leaving ends the
widget's full screen. A window that was already full screen stays so.

### Caller-owned state

The library is immediate-mode, but interaction state persists across frames in
caller-owned structs. Construct them once, thread `&mut` into the relevant
widgets each frame:

| State struct | Owns | Used by |
|---|---|---|
| `UiState` | focus, drag capture, dropdowns, scroll, tree, animations, text inputs, toasts, tooltips, full screen | `UiContext` verbs, `Frame::run` |
| `ScrollState` | scroll offset + content extent | `ScrollView`, `List`, `Table` |
| `ListState` | scroll + selection set + keyboard cursor | `List` |
| `FocusState` | single focus owner + Tab ring | `TextInput`, `Button`, `Checkbox`, `Slider` |
| `DragCapture` | single drag owner (arbitration) | `Slider`, `ScrollView`, `DragHandle`, `ColorPicker` |
| `DropdownState` | which dropdown is open + geometry | `Dropdown` |
| `TreeState` | expanded set + selection + nav ring | `TreeNode` |
| `AnimationState` | in-flight color/scalar transitions | animated widgets via `DrawContext::with_animations` |
| `DragTracker` | press origin + click-vs-drag latch | writes `input.is_dragging` / `drag_delta` |
| `ClickTracker` | double-click + hold detection | writes `input.mouse_double_clicked` / `mouse_held` |
| `CursorState` | per-frame cursor icon accumulator (the Forge cursor set; `CursorIcon::image` draws one at a scale for a custom OS cursor) | widgets request via `DrawContext::request_cursor` |

### Layout

A separate flexbox-style layout system (`layout` module) computes `Rect`s from
a tree of `VStack` / `HStack` / `Flow` / `Positioned` nodes. It does not touch
`DrawList` — resolve the layout, then draw each widget exactly once in its
resulting local rect. Supports `Fill`/`Fixed`/`Percent`/`Fit` sizing, weighted
flex-grow, `CrossAlign`, `MainAlign` (justify-content), wrap/flow, min/max
constraints, and stable node IDs for order-independent lookup.

`StackChild` is the binding-neutral declaration form for stack children, and
`LayoutResult::child_items()` returns IDs with their rects without allocating:

```rust
use wgpu_gameui::layout::{CrossAlign, HStack, LayoutNode, NodeId, Rect, StackChild};

let row = HStack::from_children(8.0, [
    StackChild::fit(label_width, 20.0).align(CrossAlign::Center).id(NodeId(1)),
    StackChild::fill(24.0).id(NodeId(2)),
    StackChild::fixed(24.0, 24.0).id(NodeId(3)),
]).layout(Rect::new(0.0, 0.0, available_width, 24.0));

ui.draw_in_rect(row.get_by_id(NodeId(1)).unwrap(), false, |ui| ui.text("URL"));
```

`Fit` uses a preferred size measured explicitly by the caller; widgets and Lua
callbacks are never run twice or retained for replay. Scripting bindings can
marshal plain child tables into `StackChild`, return ordered `children` plus a
`by_id` table from `LayoutItem`, and use `rect_begin`/`rect_end` to draw in local
rectangles. Layout `NodeId`s are independent of interaction `WidgetId`s.

For context-dependent sizing, `UiContext::measure` exposes a narrow
`MeasureContext` carrying the active style/font, logical constraints, scale
factor, and wrap policy. It returns plain `Measurement` records (minimum,
preferred, maximum, optional first baseline, and width dependency). Store those
in a reusable `MeasureBuffer`, arrange an H/V stack into a reused `LayoutResult`,
then draw each result once:

```rust,ignore
use wgpu_gameui::{MeasureBuffer, MeasureConstraints, MeasuredChild};
use wgpu_gameui::layout::{CrossAlign, LayoutResult, MainAlign, NodeId, Rect};

let label = ui.measure(MeasureConstraints::UNBOUNDED, scale, WrapMode::None, |cx| {
    cx.measure_text(cx.text_block("Player name")).measurement
});
let save = ui.measure_text_button("Save", MeasureConstraints::UNBOUNDED, scale);

scratch.clear();
scratch.push(MeasuredChild::fit(label).align(CrossAlign::Baseline).id(NodeId(1)));
scratch.push(MeasuredChild::fit(save).align(CrossAlign::Baseline).id(NodeId(2)));
scratch.arrange_hstack_into(bounds, 8.0, 0.0, MainAlign::Start, &mut layout)?;

for child in layout.child_items() {
    ui.draw_in_rect(child.rect, false, |ui| { /* one widget call */ });
}
```

A public widget measurement operation is single-shot. Width-sensitive prepared
results remember their measurement width; arrangement reports `WidthMismatch`
instead of silently remeasuring or using a stale wrapped height. See
`docs/design/contextual-widget-lifecycle.md` for the lifecycle contract.

### Theming & styling

`Theme` is a flat struct of colors + font + spacing. Every widget resolves
style through a `StyleResolver` (precedence: `StyleOverlay` → `Theme`), so a
subtree can be restyled without cloning the theme. `UiContext::set_style_color`
/ `set_style_scalar` push scoped overrides. Custom keys via
`StyleKey::custom(name)` + `Theme::register_style`. Hover/press color
transitions via `AnimationState` (eased, with a `0.0`-duration fast path that
is byte-identical to the instant path).

Verbs that take no id get one from the order they are called in. Draw the rows
of a list that can change inside `ui.keyed(&row.id, |ui| …)`, so that each row
keeps its own keyboard focus and hover fade when another is put in, removed or
moved.

With the default `bundled-font` feature, unstyled text resolves to IBM Plex Sans
(regardless of host fonts). `bundled_mono_font(&font_system)` returns the already
registered IBM Plex Mono handle for technical UI such as coordinates, shortcuts,
and status readouts; apply it per `TextBlock::with_font` or a scoped
`UiContext::font`. Both unmodified families are distributed under OFL-1.1; the
notice is included in `crates/core/assets/fonts/ibm-plex/OFL-1.1.txt`.

### Input & focus

The app fills an `InputState` struct (mouse position/buttons, scroll delta,
keyboard edges, text input, IME preedit, and a device-agnostic `NavInput` for
keyboard/gamepad navigation). The library never reads devices. Layer-aware
input dispatch (`LayerStack::input_for_base` / `input_for_layer`) sets
`mouse_consumed` so lower layers don't fire through popups/modals. Ending
the frame with the layers (`UiState::end_frame(layers.layers())`, or
`InteractionScene::end_frame` without a `UiState`) tells the retained hit
scene the same, so a widget under a modal or popup takes no click there
either, and keeps Tab inside the top modal. Draw a layer you pushed with
`UiContext::interactive_layer` (or `.on_layer(index)` over its list), which
hit-tests its widgets above the layers below. Ask whether an element is
hovered, pressed or clicked with `DrawContext::sense(id, rect)` or
`UiContext::sense` (or `Sensor::sense` with only a draw list in hand) rather
than testing the pointer by hand;
see `docs/design/pointer-sense.md`. Tab focus cycles through registered
`FocusId`s; while a modal is up, only through the modal's.

---

## Debugging & layout inspection

Positioning bugs are invisible in an immediate-mode library: a widget drawn
off-screen, overflowing its container, clipped away, or misaligned by a fraction
of a pixel produces no error — just a wrong picture. `DebugReport` closes that
gap by describing a *finished* frame.

```rust
use wgpu_gameui::debug::DebugReport;

let report = DebugReport::measured_layers(&mut layers, screen);
println!("{}", report.to_text());
report.assert_clean();                       // panics with the full dump
report.write_to_dir("target/ui-debug")?;     // frame.txt + frame.json
```

`to_text()` renders an indented tree of world-space boxes followed by a
`PROBLEMS` section; `to_json()` gives the same thing machine-readably (hand
written — the crate has no serde dependency).

```
screen 0.0,0.0 800.0x600.0   nodes=41  problems=1  text=measured
────────────────────────────────────────────────────────────────
Sidebar [scope] 0.0,0.0 240.0x600.0  declared=0.0,0.0 200.0x600.0
  chrome#3 [chrome] 8.0,8.0 224.0x32.0
  "Settings" [text] 16.0,14.0 52.1x20.0
────────────────────────────────────────────────────────────────
PROBLEMS (1):
!! WARN  overflows_declared      Sidebar
   painted 0.0,0.0 240.0x600.0 but declared 0.0,0.0 200.0x600.0 — overshoots by 40.0px
   painted outside the rect this scope declared — content is larger than the
   box reserved for it, so it will collide with whatever sits next to it
```

Every finding carries its coordinates and a `hint()` explaining the likely
cause, so the dump is actionable without reading this crate's source.

### Declaring what a region was *supposed* to fill

The report works with no instrumentation at all, and an un-instrumented node is
**not** a less-checked node. Unscoped draws are named on a best-effort basis (a
text block by its own content, an icon by its atlas key, otherwise `chrome#12`)
and nested by geometric containment, and every geometric check still runs on
them: off-screen, clipped away, text overflowing its box, degenerate primitives
dropped. A button that landed 400px below its window is reported just as loudly
whether it is called `SaveButton` or `chrome#12`. The name only decides how
legible the resulting line is.

What a *declared rect* adds is **intent**, which no amount of geometry can
recover. A draw list records what was painted, never what layout assigned — so
"this is at x=100 and should have been at x=140" is unanswerable, because the
second number existed only in the layout code that already ran.

Supplying it is not your job. **Every widget declares the rect it was handed**,
so the moment you draw a `Button` the report already knows the box that button
was supposed to fill and checks the paint against it. Application code never
types a coordinate for the benefit of the debugger — that would be absolute
positioning wearing a disguise, an assertion duplicating a number the layout
engine owns and free to go stale the moment layout changes.

Two checks fall out of that. A widget is caught **overflowing** its allocation —
the only authoritative overflow check, since a region's painted bounds are
derived from its children and so can never overflow themselves — and caught
**painting nothing** into a box it reserved, which is otherwise indistinguishable
from never having been drawn.

App-level scopes are therefore a pure **label**, useful for making a dump of a
busy frame readable:

```rust
ui.debug_scope("Sidebar", |ui| {
    ui.button("Save");
    // …
});
```

If you implement a widget of your own, declare its allocation the way this
crate's widgets do — `list.push_debug_scope_rect("MyWidget", rect)` — because at
that point you *are* the layout engine and the rect is genuinely yours to state.

One asymmetry worth knowing: **near-miss alignment** is the one check a name
does unlock. Unlike everything else here it is a claim about intent — that one
piece of layout code placed these elements and meant their edges to match — so
it runs only between named siblings *inside a scope*. Elsewhere the parent was
inferred from geometry, and an inferred parent can be a bounding box around
unrelated shapes; in this crate's own gallery that was a single node spanning the
whole page, which made every widget on it a sibling of every other. Naming a
region is what turns that analysis on for it.

Scopes cost nothing when unused: a scope records the *buffer lengths* at push
and pop, and because every geometry buffer is append-only that already delimits
its span, so no primitive method or widget has to know scopes exist.

### Clips: boundary vs viewport

A clip that erases an element is a layout bug when the clip is a hard boundary
(a window, a panel) and the entire point when it's a viewport — a scroll view
hides the rows either side of its window on every frame it works correctly.
Only the pusher knows which it meant, so say so:

```rust
list.push_clip_viewport(inner);   // scroll view, dropdown list, scrolled field
list.push_clip(bounds);           // hard boundary — losing content here is a bug
```

Content a viewport removed is tagged `off-viewport` in the tree (so you can see
*why* it didn't render) and skipped by the lint. `ScrollView`, `Dropdown` and
multiline `TextInput` already do this.

### Lints

`LintConfig` tunes the checks; the defaults are chosen to be **silent on a
correct UI**, so anything reported is worth reading. `assert_clean()` guards on
`Error` only — unambiguous defects like off-screen, clipped away by a boundary,
reserved-a-box-and-drew-nothing, or a size that collapsed to zero. Warnings
cover the merely suspicious (crossing a screen edge, overlapping a sibling, an
edge half a pixel off its neighbours); `assert_clean_at(Severity::Warning)`
tightens the floor.

One check has no geometric evidence at all: `quad` and friends return early on
a non-positive size, so a width computed as `available - padding * 2` that went
negative leaves *nothing* in any buffer. `DrawList::dropped_degenerate()` counts
those rejections, which is the only way a collapsed element can be seen.

### Screenshots

For pixels rather than boxes, the headless capture path is exported — no async,
no boilerplate, and it handles the two steps hand-rolled copies get wrong (a
clear-only pass first, and the 256-byte row-alignment de-pad on readback):

```rust
let Some(mut gpu) = HeadlessGpu::new() else { return };   // no adapter: skip
let rgba = gpu.capture_layers(&layers, (800, 600), wgpu::Color::BLACK);
write_png("frame.png", &rgba, (800, 600))?;
```

---

## Features

| Feature | Default | Description |
|---|---|---|
| `bundled-font` | ✅ | Embed IBM Plex Sans (regular/bold/italic) as the default sans-serif plus IBM Plex Mono as its technical companion. Drop ~1.5 MB if you supply your own fonts. |
| `phosphor-icons` | ✅ | Embed the Phosphor (MIT) icon font and expose the `PhosphorIcon` enum + `Icon` widget. Drop ~0.5 MB if unused. |
| `forge-cursors` | ✅ | `CursorIcon::image`: draw the Forge cursors (vendored from the design system's `tokens/cursors.css`) to RGBA at any scale, for a custom OS cursor. Pulls in `resvg` without its text or raster features. Names, hotspots, native fallbacks and SVG are there without it. |
| `headless` | ✅ | `HeadlessGpu` — offscreen device + renderer for screenshot capture in tests. Pulls in `pollster`. The dependency-free half (`capture_draw_list`, `write_png`) is always available. |
| `tracy` | ❌ | Emit `tracing` spans around the render path for Tracy profiling. |

---

## Testing & benchmarks

```bash
# Unit tests (791 tests, headless, no GPU)
cargo test --lib

# Widget gallery (headless GPU render → per-component PNGs, an index page, and a layout dump)
DISPLAY=:0 cargo test --test widget_gallery -- --ignored --nocapture
# renders in both built-in themes; for each <theme> (overlay, forge) writes
#        crates/core/test_output/widget_gallery/<theme>/<category>/<Component>.png (one per component)
#      + crates/core/test_output/widget_gallery/<theme>/<category>/<Component>/*.png (one per labeled preview)
#      + crates/core/test_output/widget_gallery/<theme>.debug.{txt,json} (the layout dump)
#    and crates/core/test_output/widget_gallery/index.html (browse them all, switch themes, see Forge coverage)

# Benchmarks (CPU-only groups need no GPU; render groups do)
DISPLAY=:0 cargo bench --bench ui_stress
```

Benchmark groups: `drawlist_build`, `frame_render`, `render_text_only`,
`nine_slice`, `icons`, `primitives_build`, `primitives_render`, `layout_resolve`,
`text_shape`, `interactive_widgets`, `text_input_edit`, `scroll_view`,
`list_virtual`, `table`, `ui_context_frame`, `animation`, `charts_build`,
`charts_render` (bar charts of 30 to 10,000 bars, plain and with an overlay
line, line charts of 30 to 100,000 points, scatters of 14 to 10,000 readings,
waffles of 100 to 10,000 cells; each prints what it drew), `strokes_build`, `strokes_render` (chart lines
of 1,000 and 10,000 points: plain, dashed, and under a translucent halo).

---

## License

MIT OR Apache-2.0, at your option.
