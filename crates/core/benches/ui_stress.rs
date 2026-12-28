//! Stress benchmarks for the UI render hot path.
//!
//! Answers "does the UI stay responsive when we draw 10k widgets a frame?" by
//! measuring the CPU cost of the per-frame pipeline at growing widget counts.
//! There is no culling in the library, so every widget is built and (for the
//! render benches) shaped/tessellated/encoded — i.e. these are worst-case,
//! everything-visible numbers.
//!
//! Run (needs a GPU adapter, like the `widget_gallery` test):
//! ```
//! DISPLAY=:0 cargo bench --bench ui_stress
//! ```
//!
//! What's measured is **CPU main-thread cost** — building the `DrawList`, then
//! `UiRenderer::render` (tessellation + MSDF text shaping + `queue.write_buffer`
//! + command encode + submit). GPU execution is async and not captured (that
//!
//! GPU execution would need timestamp queries; CPU stall is what makes a frame
//! feel unresponsive. Glyph MSDF generation is a one-time atlas cost absorbed by
//! Criterion's warmup, so steady-state samples reflect re-shaping + tessellation.
//!
//! Three groups:
//! - `drawlist_build` — CPU-only widget → `DrawList` (no GPU): geometry
//!   tessellation + `TextBlock`/string accumulation.
//! - `frame_render` — full `render()` of N chrome buttons, the same list every
//!   frame: what an idle screen costs, most of it kept from the frame before.
//! - `frame_render_moved` — the same buttons, each a pixel away from where it
//!   was the frame before, so nothing is kept: the worst case.
//! - `render_text_only` — N bare text blocks, identical vs unique labels, to
//!   attribute how much of `frame_render` is cosmic-text shaping.
//! - `target_path` — the same frame through the renderer's direct path
//!   (`Rgba8Unorm` target) and its offscreen path (`Rgba8UnormSrgb`: clear the
//!   layer, draw, composite) at 1080p and 4K, **waiting for the GPU**. The gap
//!   between the two is the offscreen cost; the budget is ≤ 1 ms per render
//!   call at 4K.
//! - `charts_build` / `charts_render` — the bar chart (30 to 10k bars, idle,
//!   hovered and with a line overlay), the line chart (30 to 100k points,
//!   idle and hovered), the scatter (14 to 10k readings) and the waffle (100
//!   to 10k cells) drawn and rendered, to find how much data a chart can
//!   take a frame. Each case's shape counts are printed once.
//! - `layer_dispatch` — a frame of a `LayerStack` with 1 to 10k layers
//!   (modals, popups and tooltips) under a held press: pushing them, then
//!   resolving the input the base and every layer sees. CPU only.
//! - `focused_text_input` — a focused field (one line, and 10 to 5,000 lines)
//!   through the renderer: an idle frame, an edit (a letter typed and taken
//!   away again) and a click. Each case first prints the cosmic-text shaping
//!   passes those frames made (`docs/design/shared-text-layout.md`).
//! - `strokes_build` / `strokes_render` — a chart line of 1k and 10k points
//!   as one polyline (solid, dashed, and a wide translucent halo): cutting it
//!   into segment records, and its frame **waiting for the GPU**, so the
//!   segment shader's fill is in the sample.

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

use wgpu_gameui::layout::{Anchor, LayoutResult, Positioned, Rect, Size, VStack};
use wgpu_gameui::{
    AnimId, AnimSlot, AnimationState, BoxShadow, Button, Checkbox, ColumnWidth, CornerRadii,
    DragCapture, DrawContext, DrawList, Easing, FocusState, FontSystemHandle, Frame, InputState,
    InteractionScene, KeyboardNav, LayerStack, List, ListItem, ListState, MAX_MENU_DEPTH,
    MeasureBuffer, MeasuredChild, Measurement, Menu, MenuBar, MenuBarState, MenuDrawEnv, MenuItem,
    NumberInput, ScrollState, ScrollView, Slider, StyleResolver, Table, TableCell, TableColumn,
    TextBlock, TextInput, TextMeasurer, Theme, UiRenderer, UiState, shaping_passes,
};
use wgpu_gameui::{
    Bar, BarChart, BarOverlay, BarSeries, LineChart, LineSeries, ScatterPlot, ScatterPoint, Stroke,
    Waffle, WaffleCategory, WaffleFill,
};
use wgpu_gameui::{
    DragItem, DragList, DragListState, Inspector, InspectorSelection, InspectorState,
    PropertyGroup, PropertyRow, PropertyScrub,
};
#[cfg(feature = "syntax-lua")]
use wgpu_gameui::{SyntaxHighlighting, SyntaxTheme};

const W: u32 = 1920;
const H: u32 = 1080;

/// Counts for the GPU render benches.
const RENDER_COUNTS: &[usize] = &[100, 1_000, 10_000];
/// Counts for the CPU-only build bench (cheap enough to push higher).
const BUILD_COUNTS: &[usize] = &[100, 1_000, 10_000, 50_000];

/// Headless GPU + renderer, plus the shared font handle every `DrawList` must
/// use so it shapes against the same font DB the renderer does.
struct Harness {
    device: wgpu::Device,
    queue: wgpu::Queue,
    ui: UiRenderer,
    view: wgpu::TextureView,
    font_system: FontSystemHandle,
    size: (u32, u32),
    /// Physical pixels per logical one, 1 unless a bench sets it.
    scale: f32,
    // Keep the target alive for `view`.
    _target: wgpu::Texture,
}

impl Harness {
    /// The default harness: a 1080p sRGB target (the renderer's offscreen path,
    /// as with a typical sRGB swapchain).
    fn new() -> Self {
        Self::with_target(wgpu::TextureFormat::Rgba8UnormSrgb, (W, H))
    }

    fn with_target(format: wgpu::TextureFormat, size: (u32, u32)) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("no GPU adapter available (run under DISPLAY=:0 with a GPU)");
        // Numbers are meaningless without knowing which adapter produced them
        // (a machine can expose a discrete GPU, an iGPU and llvmpipe).
        static REPORTED: std::sync::Once = std::sync::Once::new();
        REPORTED.call_once(|| {
            let info = adapter.get_info();
            eprintln!(
                "ui_stress adapter: {} ({:?}, {:?}, driver {})",
                info.name, info.device_type, info.backend, info.driver
            );
        });

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ui_stress device"),
            ..Default::default()
        }))
        .expect("request device");

        let font_system = wgpu_gameui::shared_font_system();
        let mut ui = UiRenderer::new(&device, &queue, format, font_system.clone());

        // A registered nine-slice for the nine-slice render bench.
        let frame = solid_with_border(32, [180, 180, 200, 255], [60, 60, 90, 255], 4);
        // Both sprites share an atlas, as an application drawing many of them should.
        let chrome = wgpu_gameui::Placement::Atlas(ui.create_atlas(1024));
        let frame_sprite = ui
            .load_sprite_rgba8(NINE_SLICE_KEY, 32, 32, &frame, chrome)
            .expect("load the frame sprite");
        ui.register_nine_slice(NINE_SLICE_KEY, frame_sprite, [4, 4, 4, 4]);

        // A registered sprite (resolved by name at draw time) for the icon bench.
        let icon = solid_with_border(32, [120, 200, 240, 255], [30, 60, 90, 255], 3);
        ui.load_sprite_rgba8(ICON_KEY, 32, 32, &icon, chrome)
            .expect("load the icon sprite");

        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui_stress target"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            device,
            queue,
            ui,
            view,
            font_system,
            size,
            scale: 1.0,
            _target: target,
        }
    }

    /// A fresh `DrawList` bound to the shared font system (avoids a per-call
    /// system-font-DB scan that `DrawList::new()` would trigger).
    fn draw_list(&self) -> DrawList {
        DrawList::with_font_system(self.font_system.clone())
    }

    /// Encode + submit one frame for `list`, draining finished GPU work without
    /// blocking on it (keeps the queue from backing up across Criterion iters).
    fn render_frame(&mut self, list: &DrawList) {
        let _ = self.encode_and_submit(list);
        self.device
            .poll(wgpu::PollType::Poll)
            .expect("failed to poll the GPU");
    }

    /// [`render_frame`](Self::render_frame), then block until the GPU has
    /// finished it — so the sample includes GPU execution (fill-rate costs
    /// such as the offscreen clear + composite), not just CPU encode.
    fn render_frame_and_wait(&mut self, list: &DrawList) {
        let _ = self.encode_and_submit(list);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("failed to wait for the GPU");
    }

    fn encode_and_submit(&mut self, list: &DrawList) -> wgpu_gameui::RenderStats {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        // One submission = one frame (see `UiRenderer::begin_frame`).
        self.ui.begin_frame();
        // Clear pass so the attachment is initialized each frame.
        {
            encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        let stats = self.ui.render(
            &self.device,
            &self.queue,
            &mut encoder,
            &self.view,
            self.size,
            self.scale,
            list,
        );
        self.queue.submit(Some(encoder.finish()));
        stats
    }
}

/// Grid cell rect for widget `i`: a `cols`-wide grid of 64×28 cells. Widgets
/// past the target bounds are still fully built/shaped (no culling).
fn grid_rect(i: usize, cols: usize) -> Rect {
    let (cw, ch) = (64.0f32, 28.0f32);
    let col = (i % cols) as f32;
    let row = (i / cols) as f32;
    Rect::new(col * cw, row * ch, cw - 4.0, ch - 4.0)
}

fn cols_for(count: usize) -> usize {
    (count as f64).sqrt().ceil() as usize
}

/// Fill `list` with `count` chrome buttons in a grid.
fn build_buttons(list: &mut DrawList, count: usize, theme: &Theme, input: &InputState) {
    build_buttons_at(list, count, 0.0, theme, input);
}

/// [`build_buttons`], every one of them `dy` further down.
fn build_buttons_at(list: &mut DrawList, count: usize, dy: f32, theme: &Theme, input: &InputState) {
    let cols = cols_for(count);
    let mut focus = FocusState::new();
    let mut ctx = DrawContext::new(list, &mut focus, theme, input, W as f32, H as f32);
    for i in 0..count {
        let mut rect = grid_rect(i, cols);
        rect.y += dy;
        Button::new("OK").draw(rect, &mut ctx);
    }
}

/// Nine-slice resource key registered in the harness.
const NINE_SLICE_KEY: &str = "bench_frame";
/// Icon sprite key registered in the harness.
const ICON_KEY: &str = "bench_icon";

/// An `n×n`-pixel sprite: a `thickness`-px border of `border` around `fill`.
/// Matches the gallery's helper so the bench nine-slice has real border texels.
fn solid_with_border(size: u32, fill: [u8; 4], border: [u8; 4], thickness: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let on_border =
                x < thickness || y < thickness || x >= size - thickness || y >= size - thickness;
            let c = if on_border { border } else { fill };
            let idx = ((y * size + x) * 4) as usize;
            out[idx..idx + 4].copy_from_slice(&c);
        }
    }
    out
}

/// Fill `list` with `count` nine-slice panels in a grid.
fn build_nine_slices(list: &mut DrawList, count: usize) {
    let cols = cols_for(count);
    for i in 0..count {
        let r = grid_rect(i, cols);
        list.nine_slice(r.x, r.y, r.width, r.height, NINE_SLICE_KEY);
    }
}

/// Fill `list` with `count` icons (resolved by name) in a grid.
fn build_icons(list: &mut DrawList, count: usize) {
    let cols = cols_for(count);
    for i in 0..count {
        let r = grid_rect(i, cols);
        list.icon(ICON_KEY, r.x, r.y, r.width, r.height);
    }
}

/// The colored-soup primitives exercised by the primitive benches. Each is a
/// distinct tessellation shape (vertex/index count and CPU cost differ): a flat
/// quad (4 verts), a rounded rect (5 strip quads + 4×8 corner tris), a 4-quad
/// outline, a single line quad, and a 16–64-segment circle fan. These are the
/// last "tessellate N shapes into a soup + re-upload the whole soup each frame"
/// path in the renderer, so we measure them to know the cost before deciding
/// whether the instancing approach (chrome/nine-slice/icons) should carry over.
const PRIMITIVE_KINDS: &[&str] = &["rect", "rounded_rect", "rect_outline", "line", "circle"];

/// Fill `list` with `count` instances of one primitive `kind` in a grid.
fn build_primitive(list: &mut DrawList, kind: &str, count: usize) {
    let cols = cols_for(count);
    let color = [0.3, 0.55, 0.85, 1.0];
    for i in 0..count {
        let r = grid_rect(i, cols);
        match kind {
            "rect" => list.quad(r.x, r.y, r.width, r.height, color),
            "rounded_rect" => list.rounded_rect(r, 6.0, color),
            "rect_outline" => list.rect_outline(r, 2.0, color),
            "line" => list.line([r.x, r.y], [r.x + r.width, r.y + r.height], 2.0, color),
            "circle" => list.circle(
                (r.x + r.width * 0.5, r.y + r.height * 0.5),
                r.height * 0.5,
                color,
            ),
            other => unreachable!("unknown primitive kind {other}"),
        }
    }
}

fn bench_drawlist_build(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut list = harness.draw_list();

    let mut group = c.benchmark_group("drawlist_build");
    for &count in BUILD_COUNTS {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                build_buttons(&mut list, count, &theme, &input);
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

fn build_shadows(list: &mut DrawList, count: usize, alternate_with_chrome: bool) {
    let cols = cols_for(count);
    let shadow = BoxShadow {
        offset: [0.0, 3.0],
        blur: 12.0,
        spread: 0.0,
        color: [0.0, 0.0, 0.0, 0.55],
        inset: false,
    };
    for i in 0..count {
        let rect = grid_rect(i, cols);
        list.box_shadow_outset(rect, CornerRadii::uniform(4.0), shadow);
        if alternate_with_chrome {
            list.chrome_rect(
                rect,
                4.0,
                1.0,
                [0.12, 0.15, 0.18, 1.0],
                [0.0, 0.0, 0.0, 0.8],
            );
        }
    }
}

fn bench_shadow_build(c: &mut Criterion) {
    let harness = Harness::new();
    let mut list = harness.draw_list();
    let mut group = c.benchmark_group("shadow_build");
    for &count in BUILD_COUNTS {
        for alternate in [false, true] {
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(
                BenchmarkId::new(
                    if alternate {
                        "alternating"
                    } else {
                        "contiguous"
                    },
                    count,
                ),
                &count,
                |b, &count| {
                    b.iter(|| {
                        list.clear();
                        build_shadows(&mut list, count, alternate);
                        std::hint::black_box(&list);
                    });
                },
            );
        }
    }
    group.finish();
}

fn bench_shadow_render(c: &mut Criterion) {
    let mut harness = Harness::new();
    let mut group = c.benchmark_group("shadow_render");
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        for alternate in [false, true] {
            let mut list = harness.draw_list();
            build_shadows(&mut list, count, alternate);
            harness.render_frame(&list);
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(
                BenchmarkId::new(
                    if alternate {
                        "alternating"
                    } else {
                        "contiguous"
                    },
                    count,
                ),
                &count,
                |b, _| b.iter(|| harness.render_frame(&list)),
            );
        }
    }
    group.finish();
}

fn bench_frame_render(c: &mut Criterion) {
    let mut harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();

    let mut group = c.benchmark_group("frame_render");
    // Render benches are heavier; trim sample size to keep wall time sane at 10k.
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        // Build the DrawList once; the bench measures the render of it.
        let mut list = harness.draw_list();
        build_buttons(&mut list, count, &theme, &input);
        // Warm the atlas/buffers once before timing.
        let stats = harness.encode_and_submit(&list);
        harness
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("failed to wait for the GPU");
        eprintln!(
            "frame_render/{count}: paint_runs={} draw_calls={} primitives={}",
            stats.paint_runs, stats.draw_calls, stats.primitives
        );

        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| harness.render_frame(&list));
        });
    }
    group.finish();
}

/// [`bench_frame_render`] with every button moved each frame.
fn bench_frame_render_moved(c: &mut Criterion) {
    let mut harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();

    let mut group = c.benchmark_group("frame_render_moved");
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        let lists = [0.0, 1.0].map(|dy| {
            let mut list = harness.draw_list();
            build_buttons_at(&mut list, count, dy, &theme, &input);
            list
        });
        harness.render_frame_and_wait(&lists[0]);
        let stats = harness.encode_and_submit(&lists[1]);
        assert_eq!(stats.plans_replayed, 0, "every frame is planned again");
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            let mut turn = 0;
            b.iter(|| {
                turn ^= 1;
                harness.render_frame(&lists[turn]);
            });
        });
    }
    group.finish();
}

/// Direct vs offscreen target path, GPU time included (see the module docs).
fn bench_target_path(c: &mut Criterion) {
    let theme = Theme::default();
    let input = InputState::default();
    let mut group = c.benchmark_group("target_path");
    group.sample_size(40);
    for (size_name, size) in [("1080p", (1920, 1080)), ("4k", (3840, 2160))] {
        for (path, format) in [
            ("direct", wgpu::TextureFormat::Rgba8Unorm),
            ("offscreen", wgpu::TextureFormat::Rgba8UnormSrgb),
        ] {
            let mut harness = Harness::with_target(format, size);
            // A light scene, so the per-call fixed cost (clear + composite of
            // the whole target) isn't drowned out by the widgets themselves.
            let mut list = harness.draw_list();
            build_buttons(&mut list, 20, &theme, &input);
            harness.render_frame_and_wait(&list);
            group.bench_function(BenchmarkId::new(path, size_name), |b| {
                b.iter(|| harness.render_frame_and_wait(&list));
            });
        }
    }
    group.finish();
}

fn bench_render_text_only(c: &mut Criterion) {
    let mut harness = Harness::new();

    let mut group = c.benchmark_group("render_text_only");
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        for unique in [false, true] {
            let cols = cols_for(count);
            let mut list = harness.draw_list();
            for i in 0..count {
                let r = grid_rect(i, cols);
                let label = if unique {
                    format!("Btn {i}")
                } else {
                    "Btn".to_string()
                };
                list.text(TextBlock::new(&label, r.x, r.y).with_size(14.0));
            }
            harness.render_frame(&list);

            let kind = if unique { "unique" } else { "same" };
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
                b.iter(|| harness.render_frame(&list))
            });
        }
    }
    group.finish();
}

fn bench_nine_slice(c: &mut Criterion) {
    let mut harness = Harness::new();

    let mut group = c.benchmark_group("nine_slice");
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        let mut list = harness.draw_list();
        build_nine_slices(&mut list, count);
        // Warm the atlas/buffers once before timing.
        harness.render_frame(&list);

        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| harness.render_frame(&list));
        });
    }
    group.finish();
}

fn bench_icons(c: &mut Criterion) {
    let mut harness = Harness::new();

    let mut group = c.benchmark_group("icons");
    group.sample_size(30);
    for &count in RENDER_COUNTS {
        let mut list = harness.draw_list();
        build_icons(&mut list, count);
        // Warm the atlas/buffers once before timing.
        harness.render_frame(&list);

        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| harness.render_frame(&list));
        });
    }
    group.finish();
}

/// CPU-only tessellation cost: build `count` of each primitive into the soup
/// (no GPU). This is the work the soup pays every frame that instancing would
/// eliminate, isolated from upload/encode.
fn bench_primitives_build(c: &mut Criterion) {
    let harness = Harness::new();
    let mut list = harness.draw_list();

    let mut group = c.benchmark_group("primitives_build");
    for &kind in PRIMITIVE_KINDS {
        for &count in BUILD_COUNTS {
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, &count| {
                b.iter(|| {
                    list.clear();
                    build_primitive(&mut list, kind, count);
                    std::hint::black_box(&list);
                });
            });
        }
    }
    group.finish();
}

/// Full per-frame render cost of `count` of each primitive: tessellation +
/// whole-soup `queue.write_buffer` + encode + submit (the real frame cost of
/// the colored-soup path, with no chrome interleaving).
fn bench_primitives_render(c: &mut Criterion) {
    let mut harness = Harness::new();

    let mut group = c.benchmark_group("primitives_render");
    group.sample_size(30);
    for &kind in PRIMITIVE_KINDS {
        for &count in RENDER_COUNTS {
            let mut list = harness.draw_list();
            build_primitive(&mut list, kind, count);
            // Warm the buffers once before timing.
            harness.render_frame(&list);

            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
                b.iter(|| harness.render_frame(&list));
            });
        }
    }
    group.finish();
}

/// Benchmark for the layout system: building and laying out a 10k-child stack.
///
/// CPU-only — no GPU needed. Builds a VStack tree once, then measures the
/// `layout()` call at growing sizes.
fn bench_layout(c: &mut Criterion) {
    let counts: &[usize] = &[100, 1_000, 10_000, 50_000];

    let mut group = c.benchmark_group("layout_resolve");
    for &count in counts {
        // Build the tree once: a single VStack with N children.
        let mut stack = VStack::new(2.0).with_padding(4.0);
        for i in 0..count {
            // Mix: mostly Fixed, every 10th is Fill, every 23rd is Fit-ish.
            if i % 10 == 0 {
                stack = stack.child_fill(60.0);
            } else if i % 23 == 0 {
                stack = stack.child_percent(0.05, 60.0);
            } else {
                stack = stack.child(20.0, 60.0);
            }
        }
        // Wrap in a Positioned so it's a full LayoutNode tree.
        let tree = Positioned::new(
            Anchor::TopLeft { offset: (0.0, 0.0) },
            Size::fixed(600.0, (count as f32 * 22.0).max(200.0)),
            stack,
        );

        group.throughput(Throughput::Elements(count as u64));
        // Fresh allocation per call (the `layout()` convenience path).
        group.bench_with_input(BenchmarkId::new("alloc", count), &count, |b, _| {
            b.iter(|| {
                let result = tree.layout_screen(1920.0, 1080.0);
                std::hint::black_box(&result);
            });
        });
        // Reused caller-owned buffer (the `layout_into` hot-loop path): the
        // per-frame Vec allocation is paid once, then amortized away.
        group.bench_with_input(BenchmarkId::new("reuse", count), &count, |b, _| {
            let mut buf = LayoutResult::default();
            b.iter(|| {
                tree.layout_screen_into(1920.0, 1080.0, &mut buf);
                std::hint::black_box(&buf);
            });
        });
    }
    group.finish();
}

/// CPU-only measured-stack arrangement. Child measurement records and both
/// output buffers are built once and reused, matching the intended frame path.
fn bench_measured_layout(c: &mut Criterion) {
    let counts: &[usize] = &[100, 1_000, 10_000, 50_000];
    let mut group = c.benchmark_group("measured_layout");
    for &count in counts {
        let mut measured = MeasureBuffer::new();
        for i in 0..count {
            let measurement = Measurement::new(
                [8.0, 20.0],
                [40.0 + (i % 7) as f32, 20.0],
                [None, Some(20.0)],
                Some(15.0),
            );
            measured.push(MeasuredChild::fit(measurement));
        }
        let bounds = Rect::new(0.0, 0.0, 600.0, count as f32 * 22.0);
        let mut out = LayoutResult::default();
        measured
            .arrange_vstack_into(
                bounds,
                2.0,
                0.0,
                wgpu_gameui::layout::MainAlign::Start,
                &mut out,
            )
            .unwrap();

        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                measured
                    .arrange_vstack_into(
                        bounds,
                        2.0,
                        0.0,
                        wgpu_gameui::layout::MainAlign::Start,
                        &mut out,
                    )
                    .unwrap();
                std::hint::black_box(&out);
            });
        });
    }
    group.finish();
}

/// Contextual text measurement throughput, including the complete structured
/// metrics path (intrinsic width, constrained shape, ink band, and font metrics).
fn bench_contextual_measure(c: &mut Criterion) {
    let counts: &[usize] = &[100, 1_000, 10_000];
    let strings: Vec<String> = (0..10_000).map(|i| format!("item {i:05}")).collect();
    let theme = Theme::default();
    let mut text = TextMeasurer::new();
    let mut group = c.benchmark_group("contextual_measure");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            b.iter(|| {
                let styles = StyleResolver::new(&theme);
                let mut cx = wgpu_gameui::MeasureContext::new(
                    &mut text,
                    styles,
                    wgpu_gameui::FontSpec::default(),
                    wgpu_gameui::MeasureConstraints::with_max_width(120.0),
                    1.0,
                    wgpu_gameui::WrapMode::Word,
                );
                for s in &strings[..count] {
                    let block = cx.text_block(s);
                    std::hint::black_box(cx.measure_text(block));
                }
            });
        });
    }
    group.finish();
}

/// CPU-only text measurement: cache-hit vs cache-miss at growing string counts.
///
/// Both paths use identical short strings so the comparison is apples-to-apples.
/// Cache-hit re-measures the same strings every iteration (hash lookup, no
/// shaping). Cache-miss measures a fresh unique string each time (FontSystem lock
/// + cosmic-text shape + insert), with the TextMeasurer cache cleared between
///
/// Iterations vary the text so every call is a genuine miss.
///
/// Note: cosmic-text has its own internal glyph cache that survives
/// `TextMeasurer::clear_cache()`, so "miss" times represent a warm-glyph-cache
/// miss (the glyphs are already rasterized), not a cold start.
fn bench_text_shape(c: &mut Criterion) {
    let mut measurer = TextMeasurer::new();
    let counts: &[usize] = &[100, 1_000, 10_000];
    const FONT_SIZE: f32 = 14.0;

    let mut group = c.benchmark_group("text_shape");
    for &count in counts {
        // Use identical string patterns for both paths.
        let hit_strings: Vec<String> = (0..count).map(|i| format!("item{i:05}")).collect();

        // Pre-populate the cache so the hit path hits.
        for s in &hit_strings {
            measurer.measure(s, FONT_SIZE, None);
        }

        // --- cache hit: all strings already in cache --------------------
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::new("cache_hit", count), &count, |b, _| {
            b.iter(|| {
                for s in &hit_strings {
                    std::hint::black_box(measurer.measure(s, FONT_SIZE, None));
                }
            });
        });

        // --- cache miss: cache cleared, entirely disjoint string set -----
        measurer.clear_cache();
        group.bench_with_input(
            BenchmarkId::new("cache_miss", count),
            &count,
            |b, &count| {
                b.iter(|| {
                    measurer.clear_cache();
                    for i in 0..count {
                        // Offset by count so these never collide with hit_strings.
                        std::hint::black_box(measurer.measure(
                            &format!("miss{i:05}x{count:05}"),
                            FONT_SIZE,
                            None,
                        ));
                    }
                });
            },
        );
    }
    group.finish();
}

/// CPU-only build of the four main interactive widget types through `DrawContext`.
///
/// Measures the per-widget cost of the `draw()` call — style lookups, geometry
/// tessellation, focus registration, and interaction edge detection — in
/// isolation (no GPU render, no UI context overhead).
fn bench_interactive_widgets(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut list = harness.draw_list();
    let counts: &[usize] = &[100, 1_000, 10_000];

    let mut group = c.benchmark_group("interactive_widgets");

    // --- Slider ----------------------------------------------------------
    for &count in counts {
        let slider = Slider::new(0.0, 1.0).with_step(0.01);
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::new("slider", count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                let mut focus = FocusState::new();
                let mut capture = DragCapture::new();
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                for i in 0..count {
                    let r = grid_rect(i, cols_for(count));
                    std::hint::black_box(slider.draw(
                        0.5,
                        i as u64, // DragId
                        &mut capture,
                        r,
                        &mut ctx,
                    ));
                }
            });
        });
    }

    // --- Checkbox --------------------------------------------------------
    for &count in counts {
        let cb = Checkbox::new();
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::new("checkbox", count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                let mut focus = FocusState::new();
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                for i in 0..count {
                    let r = grid_rect(i, cols_for(count));
                    std::hint::black_box(cb.draw(i % 2 == 0, "X", r, &mut ctx));
                }
            });
        });
    }

    // --- TextInput -------------------------------------------------------
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(
            BenchmarkId::new("text_input", count),
            &count,
            |b, &count| {
                b.iter(|| {
                    list.clear();
                    let mut focus = FocusState::new();
                    let mut ctx =
                        DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                    // Fresh TextInputs each iter — they carry internal cursor state
                    // but we want the pure draw cost, not state-accumulation effects.
                    let mut tis: Vec<TextInput> = (0..count)
                        .map(|i| {
                            let r = grid_rect(i, cols_for(count));
                            TextInput::new(r.x, r.y, r.width, r.height)
                        })
                        .collect();
                    for (i, ti) in tis.iter_mut().enumerate() {
                        std::hint::black_box(ti.draw(i as u64, &mut ctx));
                    }
                });
            },
        );
    }

    // --- NumberInput -----------------------------------------------------
    for &count in counts {
        let ni = NumberInput::new().with_range(0.0, 100.0).with_step(1.0);
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(
            BenchmarkId::new("number_input", count),
            &count,
            |b, &count| {
                b.iter(|| {
                    list.clear();
                    let mut focus = FocusState::new();
                    let mut ctx =
                        DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                    let mut tis: Vec<TextInput> = (0..count)
                        .map(|i| {
                            let r = grid_rect(i, cols_for(count));
                            TextInput::new(r.x, r.y, r.width, r.height)
                        })
                        .collect();
                    for (i, ti) in tis.iter_mut().enumerate() {
                        let r = grid_rect(i, cols_for(count));
                        std::hint::black_box(ni.draw(50.0, i as u64, ti, r, &mut ctx));
                    }
                });
            },
        );
    }

    group.finish();
}

/// CPU cost of processing key events through `TextInput` — the hot path of text
/// editing (typing, backspace, delete, arrow keys, Ctrl+A).
///
/// Each iteration creates N fresh `TextInput`s, feeds each one simulated
/// key-downs, then draws them. This isolates the edit-path cost separate from
/// pure draw.
fn bench_text_input_edit(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let counts: &[usize] = &[100, 1_000, 5_000];

    let mut group = c.benchmark_group("text_input_edit");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                let mut focus = FocusState::new();
                // One key-down edge per field: Backspace (trims last char).
                let input = InputState {
                    backspace_pressed: true,
                    ..Default::default()
                };
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                // Fresh TextInputs each iteration with a starting value so
                // backspace hit is consistent.
                let mut tis: Vec<TextInput> = (0..count)
                    .map(|i| {
                        let r = grid_rect(i, cols_for(count));
                        TextInput::new(r.x, r.y, r.width, r.height).with_value(format!("item {i}"))
                    })
                    .collect();
                for (i, ti) in tis.iter_mut().enumerate() {
                    std::hint::black_box(ti.draw(i as u64, &mut ctx));
                }
            });
        });
    }
    group.finish();
}

/// A focused `TextInput`, frame by frame through the renderer: an idle frame
/// (nothing changed, as when only the caret blinks), an edit (a letter typed
/// at the end, then taken away again: two frames) and a click. Each case first
/// prints the cosmic-text shaping passes those frames made, which the shared
/// text layout (`docs/design/shared-text-layout.md`) means to bring to none for
/// an idle frame and one per edit.
fn bench_focused_text_input(c: &mut Criterion) {
    const FIELD: u64 = 1;
    let mut harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let line = |i: usize| format!("line {i}: the quick brown fox jumps over the lazy dog");
    let mut cases = vec![(
        "single_line".to_owned(),
        TextInput::new(20.0, 20.0, 600.0, 32.0).with_value(line(0)),
    )];
    for lines in [10, 500, 5_000] {
        let value = (0..lines).map(line).collect::<Vec<_>>().join("\n");
        let field = TextInput::new(20.0, 20.0, 900.0, 700.0)
            .with_multiline(true)
            .with_value(value);
        cases.push((format!("multiline/{lines}"), field));
    }
    let idle = InputState::default();
    let typed = InputState {
        text_input: "x".into(),
        ..Default::default()
    };
    let erased = InputState {
        backspace_pressed: true,
        ..Default::default()
    };
    let click = InputState {
        mouse_x: 120.0,
        mouse_y: 30.0,
        mouse_down: true,
        mouse_clicked: true,
        mouse_click_count: 1,
        ..Default::default()
    };

    let mut group = c.benchmark_group("focused_text_input");
    group.sample_size(20);
    for (name, mut field) in cases {
        let mut focus = FocusState::new();
        focus.focus(FIELD);
        let mut frame = |field: &mut TextInput, input: &InputState| {
            list.clear();
            focus.begin_frame(input);
            {
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, input, W as f32, H as f32);
                std::hint::black_box(field.draw(FIELD, &mut ctx));
            }
            harness.render_frame(&list);
        };
        // Warm: the text drawn once, so an idle frame finds it kept.
        frame(&mut field, &idle);
        frame(&mut field, &idle);
        let before = shaping_passes();
        frame(&mut field, &idle);
        let idle_passes = shaping_passes() - before;
        let before = shaping_passes();
        frame(&mut field, &typed);
        frame(&mut field, &erased);
        let edit_passes = shaping_passes() - before;
        let before = shaping_passes();
        frame(&mut field, &click);
        let click_passes = shaping_passes() - before;
        eprintln!(
            "focused_text_input/{name}: shaping passes idle={idle_passes} \
             edit={edit_passes} (two frames) click={click_passes}"
        );

        group.bench_function(BenchmarkId::new(name.as_str(), "idle"), |b| {
            b.iter(|| frame(&mut field, &idle))
        });
        group.bench_function(BenchmarkId::new(name.as_str(), "edit"), |b| {
            b.iter(|| {
                frame(&mut field, &typed);
                frame(&mut field, &erased);
            })
        });
        group.bench_function(BenchmarkId::new(name.as_str(), "click"), |b| {
            b.iter(|| frame(&mut field, &click))
        });
    }
    group.finish();
}

/// Doctrine-sized Lua source editor cost. Separates cache-hit frames from an
/// edit that invalidates and rebuilds the Tree-sitter range cache.
#[cfg(feature = "syntax-lua")]
fn bench_lua_syntax_highlighting(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let input = InputState::default();
    let syntax = SyntaxHighlighting::lua(SyntaxTheme::default()).expect("valid bundled Lua query");
    let source = "function tick(state)\n  -- engage every live threat\n  for _, threat in ipairs(state.threats) do\n    if threat.active and state.launcher.ready then\n      launch(state.launcher.id, threat.id)\n    end\n  end\nend\n".repeat(64);
    let mut field = TextInput::new(0.0, 0.0, 900.0, 700.0)
        .with_multiline(true)
        .with_value(source);
    field.set_syntax_highlighting(Some(syntax));

    let mut group = c.benchmark_group("lua_syntax_highlighting");
    group.throughput(Throughput::Bytes(field.value.len() as u64));
    group.bench_function("cached_draw", |b| {
        b.iter(|| {
            list.clear();
            let mut focus = FocusState::new();
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &input, 900.0, 700.0);
            std::hint::black_box(field.draw(1, &mut ctx));
        });
    });
    let mut next_suffix = ' ';
    group.bench_function("edit_and_rehighlight", |b| {
        b.iter(|| {
            field.value.pop();
            field.value.push(next_suffix);
            next_suffix = if next_suffix == ' ' { '\t' } else { ' ' };
            list.clear();
            let mut focus = FocusState::new();
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &input, 900.0, 700.0);
            std::hint::black_box(field.draw(1, &mut ctx));
        });
    });
    group.finish();
}

#[cfg(not(feature = "syntax-lua"))]
fn bench_lua_syntax_highlighting(_: &mut Criterion) {}

/// CPU-only cost of drawing N `ScrollView` regions, each wrapping a simple
/// content closure (a handful of quads). Measures the scroll-clip + transform +
/// scrollbar overhead independent of the content.
fn bench_scroll_view(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let counts: &[usize] = &[100, 1_000, 10_000];
    let style = StyleResolver::new(&theme);

    let mut group = c.benchmark_group("scroll_view");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                let mut input = InputState::default();
                for i in 0..count {
                    let mut state = ScrollState::new();
                    state.content_size = [200.0, 500.0]; // scrollable content
                    let r = Rect::new(
                        (i * 64) as f32 % (W as f32 - 200.0),
                        (i / 10) as f32 * 160.0,
                        200.0,
                        150.0,
                    );
                    let sv = ScrollView::new(r);
                    sv.draw(&mut state, &mut list, &style, &mut input, |list, inner| {
                        // Simulate a small content payload: 5 colored quads.
                        list.quad(inner.x, inner.y, inner.width, 30.0, [0.2, 0.3, 0.8, 1.0]);
                        list.quad(
                            inner.x,
                            inner.y + 60.0,
                            inner.width,
                            30.0,
                            [0.3, 0.6, 0.3, 1.0],
                        );
                        list.quad(
                            inner.x,
                            inner.y + 120.0,
                            inner.width,
                            30.0,
                            [0.8, 0.3, 0.2, 1.0],
                        );
                        list.quad(
                            inner.x,
                            inner.y + 250.0,
                            inner.width,
                            30.0,
                            [0.5, 0.3, 0.7, 1.0],
                        );
                        list.quad(
                            inner.x,
                            inner.y + 400.0,
                            inner.width,
                            30.0,
                            [0.2, 0.7, 0.7, 1.0],
                        );
                    });
                }
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// CPU-only cost of one `Inspector` frame holding `count` property rows in
/// groups of ten. The inspector draws every row, scrolled into view or not
/// (the clip hides the rest), so this is its whole cost. A real inspector
/// holds tens of rows; budget ≤ 0.5 ms at 100 rows, and cost linear in rows
/// past that.
fn bench_inspector(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut list = harness.draw_list();
    let counts: &[usize] = &[10, 100, 1_000];
    let names = ["Position X", "Position Y", "Position Z", "Mass"];

    let mut group = c.benchmark_group("inspector");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            let inspector = Inspector::new(InspectorSelection::Single {
                name: "Bridge_A",
                path: Some("Level_01 / Bridge_A"),
            })
            .dirty(true);
            let mut state = InspectorState::new();
            let mut scrub = PropertyScrub::new();
            let mut capture = DragCapture::default();
            let mut open = vec![true; count.div_ceil(10)];
            b.iter(|| {
                list.clear();
                let mut focus = FocusState::new();
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                let rect = Rect::new(0.0, 0.0, theme.inspector_width, 600.0);
                inspector.draw_with(rect, &mut state, &mut ctx, |body, ctx| {
                    for (g, open) in open.iter_mut().enumerate() {
                        PropertyGroup::new("Transform").draw_in(body, open, ctx, |rows, ctx| {
                            for i in (g * 10)..((g + 1) * 10).min(count) {
                                PropertyRow::new(names[i % names.len()]).unit("m").draw(
                                    i as u64,
                                    rows.row(),
                                    i as f64 * 0.5,
                                    &mut scrub,
                                    &mut capture,
                                    ctx,
                                );
                            }
                        });
                    }
                });
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// CPU-only cost of one `DragList` frame with `count` items in a 400 px
/// well. Rows past the well's bottom aren't drawn, so the cost should stay
/// flat as `count` grows; budget ≤ 0.1 ms at any count.
fn bench_drag_list(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut list = harness.draw_list();
    let counts: &[usize] = &[10, 1_000, 100_000];
    let labels: Vec<String> = (0..100_000).map(|i| format!("Layer {i}")).collect();

    let mut group = c.benchmark_group("drag_list");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        let items: Vec<DragItem> = labels[..count].iter().map(|l| DragItem::new(l)).collect();
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            let drag_list = DragList::new(&items);
            let mut state = DragListState::new();
            let mut capture = DragCapture::default();
            b.iter(|| {
                list.clear();
                let mut focus = FocusState::new();
                let mut ctx =
                    DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
                drag_list.draw(
                    1,
                    Rect::new(0.0, 0.0, 240.0, 400.0),
                    &mut state,
                    &mut capture,
                    &mut ctx,
                );
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// CPU-only cost of drawing one virtualized `List` with `count` logical items
/// (the widget draws only the visible subset). Measures the culling + selection +
/// scroll interaction cost, not the item closure (which is a no-op label).
fn bench_list_virtual(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let style = StyleResolver::new(&theme);
    let counts: &[usize] = &[1_000, 10_000, 100_000];

    let mut group = c.benchmark_group("list_virtual");
    for &count in counts {
        let lw = List::new();
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            b.iter(|| {
                list.clear();
                let mut state = ListState::default();
                let mut input = InputState::default();
                lw.draw(
                    Rect::new(0.0, 0.0, 300.0, 600.0),
                    count,
                    &mut state,
                    &mut list,
                    &style,
                    &mut input,
                    |list, rect, item: ListItem| {
                        // Minimal closure: one text label per visible row.
                        list.text(TextBlock::new(
                            format!("Item {}", item.index),
                            rect.x,
                            rect.y,
                        ));
                    },
                );
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// CPU-only cost of a frame's layer dispatch: clear the stack, push `count`
/// layers (a modal under popups and tooltips), and resolve the input the base
/// and every layer sees while a press that began on the modal is held. Each
/// layer asks once, as a host drawing every layer would.
fn bench_layer_dispatch(c: &mut Criterion) {
    // Shared, as a host's is: a stack without one gives every layer it
    // pushes a font system of its own, which scans the system's fonts.
    let font_system = wgpu_gameui::shared_font_system();
    let mut group = c.benchmark_group("layer_dispatch");
    for &count in &[1usize, 10, 100, 1_000, 10_000] {
        let mut layers = LayerStack::with_font_system(font_system.clone());
        let press = InputState {
            mouse_x: 400.0,
            mouse_y: 300.0,
            mouse_down: true,
            mouse_clicked: true,
            ..InputState::default()
        };
        let held = InputState {
            mouse_clicked: false,
            ..press.clone()
        };
        let frame = |layers: &mut LayerStack, input: &InputState| {
            layers.clear();
            for i in 0..count {
                let at = (i % 64) as f32 * 12.0;
                let rect = Rect::new(at, at, 200.0, 120.0);
                match i % 3 {
                    _ if i == 0 => layers.push_modal(Rect::new(0.0, 0.0, W as f32, H as f32)),
                    1 => layers.push_popup(rect),
                    _ => layers.push_tooltip(rect),
                };
                layers.pop_layer();
            }
            let mut consumed = usize::from(layers.input_for_base(input).mouse_consumed);
            for index in 0..count {
                consumed += usize::from(layers.input_for_layer(index, input).mouse_consumed);
            }
            consumed
        };
        frame(&mut layers, &press);
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| std::hint::black_box(frame(&mut layers, &held)));
        });
    }
    group.finish();
}

/// CPU-only cost of drawing a `Table` with a fixed column layout and `count`
/// rows, each with a few cells. Measures header + row chrome + scroll overhead.
fn bench_table(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let mut list = harness.draw_list();
    let style = StyleResolver::new(&theme);
    let row_counts: &[usize] = &[100, 1_000, 10_000];

    let columns = [
        TableColumn::new("Name", ColumnWidth::Flex(0.4)),
        TableColumn::new("Age", ColumnWidth::Fixed(60.0)),
        TableColumn::new("Score", ColumnWidth::Flex(0.3)),
        TableColumn::new("Rank", ColumnWidth::Flex(0.3)),
    ];

    let mut group = c.benchmark_group("table");
    for &rows in row_counts {
        // Build the cell grid once.
        let data: Vec<Vec<TableCell>> = (0..rows)
            .map(|i| {
                vec![
                    TableCell::new(format!("Item {i}")),
                    TableCell::new(format!("{}", 20 + (i % 50) as u32)),
                    TableCell::new(format!("{:.1}", (i as f64 * 7.3) % 100.0)),
                    TableCell::new(format!("#{}", i + 1)),
                ]
            })
            .collect();
        let table = Table::new(&columns);
        group.throughput(Throughput::Elements(rows as u64));
        group.bench_with_input(BenchmarkId::from_parameter(rows), &rows, |b, _| {
            b.iter(|| {
                list.clear();
                let mut scroll = ScrollState::new();
                let mut input = InputState::default();
                table.draw(
                    Rect::new(0.0, 0.0, 600.0, 400.0),
                    &data,
                    &mut scroll,
                    &mut list,
                    &style,
                    &mut input,
                );
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// Overhead of the `Frame::run` / `UiContext` interactive façade vs raw widgets.
///
/// Builds N `text_button` + `checkbox` + `slider` + `text_input` verbs through
/// the auto-advancing facade. Measures the `UiState::begin_frame`/`end_frame`
/// cost plus the per-verb `UiContext` indirection.
fn bench_ui_context_frame(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let counts: &[usize] = &[100, 1_000, 10_000];

    let mut group = c.benchmark_group("ui_context_frame");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            let mut list = harness.draw_list();
            b.iter(|| {
                list.clear();
                let mut input = InputState::default();
                let mut state = UiState::new();
                Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |ui| {
                    for i in 0..count {
                        ui.text_button(&format!("Btn {i}"), None, None);
                        ui.checkbox("X", i % 2 == 0);
                        ui.slider(i as u64, 0.5, 0.0, 1.0, None);
                        let mut buf = format!("field {i}");
                        ui.text_input(i as u64, &mut buf, "placeholder", None);
                    }
                });
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// CPU cost of `AnimationState::tick` + `animate_color` for N unique widget IDs.
///
/// Simulates a frame where N widgets each request an eased color transition
/// (the common pattern for hover/press feedback). Each `animate_color` call
/// does a hash lookup + lerp; `tick` reaps stale entries.
const MENU_LEVEL_8: &[MenuItem<'static>] = &[
    MenuItem::new("Final leaf — export the complete production workspace").shortcut("Ctrl+Shift+E"),
    MenuItem::new("Final leaf — rebuild all generated navigation meshes"),
    MenuItem::new("Final leaf — validate every referenced content package"),
    MenuItem::new("Final leaf — publish diagnostics and frame captures"),
    MenuItem::separator(),
    MenuItem::new("Final leaf — close the recursive menu benchmark"),
];
const MENU_LEVEL_7: &[MenuItem<'static>] = &[
    MenuItem::new("Level 7 — deployment and packaging operations").with_children(MENU_LEVEL_8),
    MenuItem::new("Level 7 — prepare platform-specific asset bundles"),
    MenuItem::new("Level 7 — inspect signing and entitlement settings"),
    MenuItem::new("Level 7 — compare staged release manifests"),
    MenuItem::separator(),
    MenuItem::new("Level 7 — disabled production operation").enabled(false),
];
const MENU_LEVEL_6: &[MenuItem<'static>] = &[
    MenuItem::new("Level 6 — world streaming and partition controls").with_children(MENU_LEVEL_7),
    MenuItem::new("Level 6 — rebuild hierarchical level-of-detail data"),
    MenuItem::new("Level 6 — inspect persistent streaming overrides"),
    MenuItem::new("Level 6 — validate cross-partition object references"),
    MenuItem::separator(),
    MenuItem::new("Level 6 — show advanced streaming diagnostics").checked(true),
];
const MENU_LEVEL_5: &[MenuItem<'static>] = &[
    MenuItem::new("Level 5 — rendering and visualization controls").with_children(MENU_LEVEL_6),
    MenuItem::new("Level 5 — capture a complete renderer diagnostics frame"),
    MenuItem::new("Level 5 — rebuild virtual texture residency metadata"),
    MenuItem::new("Level 5 — inspect all active post-process volumes"),
    MenuItem::separator(),
    MenuItem::new("Level 5 — use deterministic render scheduling").checked(true),
];
const MENU_LEVEL_4: &[MenuItem<'static>] = &[
    MenuItem::new("Level 4 — simulation and deterministic replay").with_children(MENU_LEVEL_5),
    MenuItem::new("Level 4 — record a multi-system simulation snapshot"),
    MenuItem::new("Level 4 — compare authoritative replay checkpoints"),
    MenuItem::new("Level 4 — inspect fixed-step scheduling diagnostics"),
    MenuItem::separator(),
    MenuItem::new("Level 4 — pause background simulation workers"),
];
const MENU_LEVEL_3: &[MenuItem<'static>] = &[
    MenuItem::new("Level 3 — content validation and dependency tools").with_children(MENU_LEVEL_4),
    MenuItem::new("Level 3 — scan all packages for missing dependencies"),
    MenuItem::new("Level 3 — rebuild searchable content metadata"),
    MenuItem::new("Level 3 — report duplicated production resources"),
    MenuItem::separator(),
    MenuItem::new("Level 3 — include optional editor-only content").checked(true),
];
const MENU_LEVEL_2: &[MenuItem<'static>] = &[
    MenuItem::new("Level 2 — project maintenance and migration").with_children(MENU_LEVEL_3),
    MenuItem::new("Level 2 — migrate selected resources to current schema"),
    MenuItem::new("Level 2 — consolidate redirectors across all packages"),
    MenuItem::new("Level 2 — inspect source-control reconciliation status"),
    MenuItem::separator(),
    MenuItem::new("Level 2 — preserve compatibility metadata").checked(true),
];
const MENU_LEVEL_1: &[MenuItem<'static>] = &[
    MenuItem::new("Level 1 — recursive production tool collection").with_children(MENU_LEVEL_2),
    MenuItem::new("Level 1 — open representative workspace configuration"),
    MenuItem::new("Level 1 — save all modified production resources").shortcut("Ctrl+Shift+S"),
    MenuItem::new("Level 1 — inspect project-wide operation history"),
    MenuItem::separator(),
    MenuItem::new("Level 1 — enable detailed operation logging").checked(true),
];
const RECURSIVE_BENCH_MENUS: &[Menu<'static>] =
    &[Menu::new("Production Tools").with_items(MENU_LEVEL_1)];

/// CPU-only steady-state cost of an adversarial recursive menubar frame.
///
/// The static model opens all [`MAX_MENU_DEPTH`] columns; every column contains
/// wide production-style labels and six rows. Each timed iteration performs the
/// public frame contract: clear retained frame structures, begin input/dispatch,
/// push popup layers, build and measure the base bar plus all eight columns,
/// paint those columns into their draw lists, and end dispatch/focus state. It
/// does not call `UiRenderer` or submit GPU work.
///
/// Menu state, the base draw list, interaction scene, focus, input, and layer
/// stack are retained across iterations. `LayerStack::clear` currently drops
/// popup `DrawList`s, and text primitives own their `String`s, so allocations
/// required by those public ownership boundaries are intentionally included;
/// this benchmark does not claim a zero-allocation frame.
fn bench_recursive_menu(c: &mut Criterion) {
    const BAR: u64 = 0xB3EC_0001;
    let harness = Harness::new();
    let theme = Theme::default();
    let mut state = MenuBarState::new();
    let mut layers = LayerStack::with_font_system(harness.font_system.clone());
    let mut interactions = InteractionScene::new();
    let mut focus = FocusState::new();
    let mut input = InputState {
        alt_pressed: true,
        alt_released: true,
        nav: wgpu_gameui::NavInput {
            down: true,
            ..Default::default()
        },
        ..Default::default()
    };

    // Open the root through public input, then extend it through the public
    // retained-state API. Setup is intentionally outside Criterion timing.
    state.begin_frame(&mut input);
    interactions.begin_frame(&input);
    focus.begin_frame(&input);
    {
        let mut ctx = DrawContext::new(
            layers.base_mut(),
            &mut focus,
            &theme,
            &input,
            W as f32,
            H as f32,
        )
        .with_interactions(&mut interactions);
        MenuBar::new(BAR, RECURSIVE_BENCH_MENUS).draw(
            Rect::new(0.0, 0.0, W as f32, 28.0),
            &mut state,
            &mut ctx,
        );
    }
    state.end_frame(&mut focus);
    interactions.end_frame(layers.layers());
    focus.end_frame(None);
    input.end_frame();
    assert_eq!(state.open_menu(), Some(0));
    assert!(state.set_open_path(RECURSIVE_BENCH_MENUS, &[0; MAX_MENU_DEPTH - 1]));

    let mut frame = || {
        layers.clear();
        state.begin_frame(&mut input);
        interactions.begin_frame(&input);
        focus.begin_frame(&input);
        let slots = state.push_open_layers(&mut layers);
        let base_input = layers.input_for_base(&input);
        {
            let mut ctx = DrawContext::new(
                layers.base_mut(),
                &mut focus,
                &theme,
                &base_input,
                W as f32,
                H as f32,
            )
            .with_interactions(&mut interactions);
            MenuBar::new(BAR, RECURSIVE_BENCH_MENUS).draw(
                Rect::new(0.0, 0.0, W as f32, 28.0),
                &mut state,
                &mut ctx,
            );
        }
        let mut env = MenuDrawEnv {
            theme: &theme,
            style: None,
            input: &input,
            focus: &mut focus,
            interactions: &mut interactions,
            animations: None,
            cursor: None,
            screen_width: W as f32,
            screen_height: H as f32,
        };
        let activated = state.draw_open_layers(&mut layers, slots, RECURSIVE_BENCH_MENUS, &mut env);
        state.end_frame(&mut focus);
        interactions.end_frame(layers.layers());
        focus.end_frame(None);
        input.end_frame();
        std::hint::black_box((activated, &layers));
    };

    // Promote geometry and populate retained capacities before Criterion starts.
    frame();
    frame();
    c.bench_function("recursive_menu/max_depth_wide_columns", |b| {
        b.iter(&mut frame)
    });
}

fn bench_animation(c: &mut Criterion) {
    let counts: &[usize] = &[100, 1_000, 10_000];

    let mut group = c.benchmark_group("animation");
    for &count in counts {
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, &count| {
            let mut anim = AnimationState::new();
            // First frame: settle all targets (no transition).
            anim.tick(0.016);
            for i in 0..count {
                anim.animate_color(
                    AnimId::new("Button", i as u64),
                    AnimSlot::Bg,
                    [0.3, 0.5, 0.8, 1.0],
                    0.12,
                    Easing::EaseOut,
                );
            }
            b.iter(|| {
                anim.tick(0.016);
                for i in 0..count {
                    // Alternate between two target colors so the transition
                    // is always in-flight (re-basing each iteration).
                    let target = if i % 2 == 0 {
                        [0.3, 0.5, 0.8, 1.0]
                    } else {
                        [0.8, 0.5, 0.3, 1.0]
                    };
                    std::hint::black_box(anim.animate_color(
                        AnimId::new("Button", i as u64),
                        AnimSlot::Bg,
                        target,
                        0.12,
                        Easing::EaseOut,
                    ));
                }
            });
        });
    }
    group.finish();
}

/// Bar counts for the chart benches: a month, a quarter and a year of days,
/// then two past anything a chart a screen wide can give a pixel each.
const CHART_BARS: &[usize] = &[30, 90, 365, 2_000, 10_000];
/// Waffle cell counts: Forge's 10×10, then denser grids.
const WAFFLE_CELLS: &[usize] = &[100, 400, 2_500, 10_000];
/// Line chart point counts: a month and a year of days, then past two points
/// a pixel, where each column keeps only its lowest and highest.
const LINE_POINTS: &[usize] = &[30, 365, 2_000, 10_000, 100_000];
/// Scatter reading counts: Forge's fortnight, then many more (a scatter
/// draws every reading).
const SCATTER_POINTS: &[usize] = &[14, 100, 1_000, 10_000];
/// The usage card's lines: the window filled, the peaks with dots, and the
/// projection dashed.
const LINE_COLORS: [[f32; 4]; 3] = [
    [0.35, 0.62, 0.85, 1.0],
    [0.45, 0.75, 0.50, 1.0],
    [0.35, 0.62, 0.85, 1.0],
];
/// A wide dialog's chart.
const CHART_W: f32 = 900.0;
const CHART_SERIES: [BarSeries<'static>; 4] = [
    BarSeries {
        name: "Input",
        color: [0.35, 0.62, 0.85, 1.0],
        estimated: false,
    },
    BarSeries {
        name: "Output",
        color: [0.85, 0.55, 0.30, 1.0],
        estimated: false,
    },
    BarSeries {
        name: "Thinking",
        color: [0.62, 0.45, 0.85, 1.0],
        estimated: true,
    },
    BarSeries {
        name: "Cache",
        color: [0.55, 0.55, 0.55, 1.0],
        estimated: false,
    },
];

/// `bars` days of [`CHART_SERIES`], each with a cap and the newest running,
/// as the usage window draws them: every part of a bar is exercised. With
/// them, as many points of three lines (one filled, one with dots and gaps,
/// one an estimated tail), a share a bar for an overlay, and readings for a
/// scatter, every tenth flagged.
struct ChartData {
    labels: Vec<String>,
    segments: Vec<[f64; 4]>,
    lines: [Vec<Option<f64>>; 3],
    shares: Vec<Option<f64>>,
    readings: Vec<ScatterPoint<'static>>,
}

impl ChartData {
    fn new(bars: usize) -> Self {
        let wave = |i: usize, period: f64| (i as f64 / period).sin();
        let tail = bars - bars / 10;
        Self {
            lines: [
                (0..bars)
                    .map(|i| Some(0.5 + 0.3 * wave(i, 11.0) + 0.02 * (i % 7) as f64))
                    .collect(),
                (0..bars)
                    .map(|i| (i % 97 != 0).then(|| 0.4 + 0.25 * wave(i, 5.0)))
                    .collect(),
                (0..bars)
                    .map(|i| (i >= tail).then(|| 0.6 + 0.001 * (i - tail) as f64))
                    .collect(),
            ],
            shares: (0..bars)
                .map(|i| (i % 23 != 0).then_some(0.2 + 0.05 * (i % 13) as f64))
                .collect(),
            readings: (0..bars)
                .map(|i| ScatterPoint {
                    x: i as f64 / bars.max(2).saturating_sub(1) as f64,
                    y: 40.0 + 8.0 * wave(i, 3.0) + if i % 10 == 0 { 30.0 } else { 0.0 },
                    flagged: i % 10 == 0,
                    tip: None,
                })
                .collect(),
            labels: (0..bars)
                .map(|i| format!("{:02}-{:02}", 1 + i / 28 % 12, 1 + i % 28))
                .collect(),
            segments: (0..bars)
                .map(|i| {
                    let f = (i % 17) as f64;
                    [
                        1000.0 + 90.0 * f,
                        400.0 + 25.0 * f,
                        50.0 * (i % 5) as f64,
                        200.0,
                    ]
                })
                .collect(),
        }
    }

    fn bars(&self) -> Vec<Bar<'_>> {
        let n = self.labels.len();
        self.labels
            .iter()
            .zip(&self.segments)
            .enumerate()
            .map(|(i, (label, segments))| Bar {
                label,
                long_label: label,
                segments,
                reference: Some(4000.0),
                current: i + 1 == n,
            })
            .collect()
    }

    fn line_series(&self) -> [LineSeries<'_>; 3] {
        let names = ["Weekly window", "5-hour peak", "Weekly · projected"];
        std::array::from_fn(|k| LineSeries {
            name: names[k],
            color: LINE_COLORS[k],
            values: &self.lines[k],
            dots: k == 1,
            area: k == 0,
            estimated: k == 2,
        })
    }
}

fn percent(value: f64) -> String {
    format!("{:.0}%", value * 100.0)
}

fn chart_format(value: f64) -> String {
    format!("{:.1}k", value / 1000.0)
}

/// The pointer over the middle of the plot, so a bar is lit, the others
/// dimmed, and its tooltip drawn.
fn chart_hover() -> InputState {
    InputState {
        mouse_x: 20.0 + CHART_W * 0.5,
        mouse_y: 120.0,
        ..Default::default()
    }
}

/// Draw `chart` as a caller does: the chart, then its tooltip when one is up.
fn build_bar_chart(
    list: &mut DrawList,
    chart: &BarChart<'_>,
    s: &StyleResolver,
    input: &InputState,
) {
    let out = chart.draw(20.0, 20.0, CHART_W, list, s, input);
    if let Some(tip) = out.tooltip {
        chart.draw_tooltip(&tip, Rect::new(0.0, 0.0, W as f32, H as f32), list, s);
    }
}

/// Five categories: four solid, and free space hatched as the context
/// popover draws it.
fn waffle_categories() -> [WaffleCategory<'static>; 5] {
    let solid = |name, color| WaffleCategory {
        name,
        amount: "12.4k",
        percent: "6.2%",
        fill: WaffleFill::Solid(color),
        aside: false,
    };
    [
        solid("System prompt", [0.35, 0.62, 0.85, 1.0]),
        solid("Tools", [0.85, 0.55, 0.30, 1.0]),
        solid("Messages", [0.62, 0.45, 0.85, 1.0]),
        solid("Memory", [0.45, 0.75, 0.50, 1.0]),
        WaffleCategory {
            name: "Free space",
            amount: "80k",
            percent: "40%",
            fill: WaffleFill::Hatched,
            aside: true,
        },
    ]
}

/// `count` cells, the first `solid` share of them in the four solid
/// categories and the rest free space.
fn waffle_cells(count: usize, solid: f32) -> Vec<u8> {
    let taken = (count as f32 * solid) as usize;
    (0..count)
        .map(|i| {
            if i < taken {
                (i * 4 / taken.max(1)) as u8
            } else {
                4
            }
        })
        .collect()
}

/// The chart cases: name, then how many bars, points, readings or cells.
fn chart_cases() -> Vec<(&'static str, usize)> {
    let mut cases = Vec::new();
    for &bars in CHART_BARS {
        cases.push(("bar_chart", bars));
        cases.push(("bar_chart_hovered", bars));
        cases.push(("bar_chart_overlay", bars));
    }
    for &points in LINE_POINTS {
        cases.push(("line_chart", points));
        cases.push(("line_chart_hovered", points));
    }
    for &readings in SCATTER_POINTS {
        cases.push(("scatter", readings));
    }
    for &cells in WAFFLE_CELLS {
        cases.push(("waffle_solid", cells));
        cases.push(("waffle_free", cells));
    }
    cases
}

/// Build chart case `kind` of `count` into `list`.
fn build_chart(list: &mut DrawList, s: &StyleResolver, kind: &str, data: &ChartData, cells: &[u8]) {
    match kind {
        "bar_chart" | "bar_chart_hovered" => {
            let bars = data.bars();
            let format = chart_format;
            let mut chart = BarChart::new(&bars, &CHART_SERIES, &format);
            let input = if kind == "bar_chart" {
                InputState::default()
            } else {
                chart = chart.hovered(Some(bars.len() / 2));
                chart_hover()
            };
            build_bar_chart(list, &chart, s, &input);
        }
        "bar_chart_overlay" => {
            let bars = data.bars();
            let format = chart_format;
            let overlay = BarOverlay {
                label: "Thinking share",
                color: [0.80, 0.72, 0.95, 1.0],
                values: &data.shares,
                max: Some(1.0),
                format: &percent,
            };
            let chart = BarChart::new(&bars, &CHART_SERIES, &format).overlay(overlay);
            build_bar_chart(list, &chart, s, &InputState::default());
        }
        "line_chart" | "line_chart_hovered" => {
            let series = data.line_series();
            let format = percent;
            let chart = LineChart::new(&series, &format)
                .current(data.labels.len() - 1)
                .reference(1.0)
                .reference_label("limit");
            let input = if kind == "line_chart" {
                InputState::default()
            } else {
                chart_hover()
            };
            let out = chart.draw(20.0, 20.0, CHART_W, list, s, &input);
            if let Some(tip) = out.tooltip {
                chart.draw_tooltip(&tip, Rect::new(0.0, 0.0, W as f32, H as f32), list, s);
            }
        }
        "scatter" => {
            let format = chart_format;
            ScatterPlot::new(&data.readings, &format)
                .reference(40.0)
                .draw(20.0, 20.0, CHART_W, list, s, &InputState::default());
        }
        _ => {
            let categories = waffle_categories();
            let columns = (cells.len() as f64).sqrt().ceil() as usize;
            Waffle::new(&categories, cells, columns).draw(
                20.0,
                20.0,
                CHART_W,
                list,
                s,
                &InputState::default(),
            );
        }
    }
}

/// CPU cost of drawing the charts into a `DrawList` each frame, as the
/// immediate-mode caller does: the bar chart at a month to 10k bars (idle,
/// hovered with its tooltip, and with an overlay line), the line chart at a
/// month to 100k points (idle, and hovered with its guide and tooltip), the
/// scatter at 14 to 10k readings, and the waffle at 100 to 10k cells (all
/// solid, and 40% hatched free space). Each case's shape and text counts are
/// printed once, so the timings can be read against what was drawn.
fn bench_charts_build(c: &mut Criterion) {
    let harness = Harness::new();
    let theme = Theme::default();
    let s = StyleResolver::new(&theme);
    let mut list = harness.draw_list();

    let mut group = c.benchmark_group("charts_build");
    for (kind, count) in chart_cases() {
        let data = ChartData::new(count);
        let cells = waffle_cells(count, if kind == "waffle_free" { 0.6 } else { 1.0 });
        list.clear();
        build_chart(&mut list, &s, kind, &data, &cells);
        let counts = list.prim_counts();
        eprintln!(
            "charts_build/{kind}/{count}: {} primitives, {} soup vertices, {} texts",
            counts.total(),
            counts.vertices,
            counts.texts
        );
        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
            b.iter(|| {
                list.clear();
                build_chart(&mut list, &s, kind, &data, &cells);
                std::hint::black_box(&list);
            });
        });
    }
    group.finish();
}

/// Full render cost of each chart case, built once: tessellation upload,
/// text shaping, encode and submit (see [`bench_frame_render`]).
fn bench_charts_render(c: &mut Criterion) {
    let mut harness = Harness::new();
    let theme = Theme::default();
    let s = StyleResolver::new(&theme);

    let mut group = c.benchmark_group("charts_render");
    group.sample_size(30);
    for (kind, count) in chart_cases() {
        let data = ChartData::new(count);
        let cells = waffle_cells(count, if kind == "waffle_free" { 0.6 } else { 1.0 });
        let mut list = harness.draw_list();
        build_chart(&mut list, &s, kind, &data, &cells);
        // Warm the glyph atlas and buffers once before timing.
        harness.render_frame(&list);
        let stats = harness.ui.frame_stats();
        eprintln!(
            "charts_render/{kind}/{count}: {} draw calls, {} paint runs, {} KiB uploaded",
            stats.draw_calls,
            stats.paint_runs,
            stats.buffer_bytes_uploaded / 1024
        );

        group.throughput(Throughput::Elements(count as u64));
        group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
            b.iter(|| harness.render_frame(&list));
        });
    }
    group.finish();
}

/// A chart-like line of `count` points across the target.
fn chart_points(count: usize) -> Vec<[f32; 2]> {
    (0..count)
        .map(|i| {
            let x = 10.0 + i as f32 * (W as f32 - 20.0) / count as f32;
            let y = H as f32 * 0.5 + 400.0 * (i as f32 * 0.37).sin() * (i as f32 * 0.013).cos();
            [x, y]
        })
        .collect()
}

/// The strokes a line chart draws: a solid line, a dashed one (estimates),
/// and a wide translucent halo under the line.
const STROKE_KINDS: &[&str] = &["polyline", "dashed", "halo"];

fn build_stroke(list: &mut DrawList, kind: &str, points: &[[f32; 2]]) {
    let stroke = match kind {
        "polyline" => Stroke::new(1.5),
        "dashed" => Stroke::new(1.5).dashed(4.0, 3.0),
        "halo" => Stroke::new(3.5),
        other => unreachable!("unknown stroke kind {other}"),
    };
    let color = if kind == "halo" {
        [0.0, 0.0, 0.0, 0.55]
    } else {
        [0.3, 0.55, 0.85, 1.0]
    };
    list.stroke_polyline(points, &stroke, color);
}

/// CPU cost of cutting a `count`-point polyline into segment records.
fn bench_strokes_build(c: &mut Criterion) {
    let harness = Harness::new();
    let mut list = harness.draw_list();
    let mut group = c.benchmark_group("strokes_build");
    for &kind in STROKE_KINDS {
        for &count in &[1_000usize, 10_000] {
            let points = chart_points(count);
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
                b.iter(|| {
                    list.clear();
                    build_stroke(&mut list, kind, &points);
                    std::hint::black_box(&list);
                });
            });
        }
    }
    group.finish();
}

/// A `count`-point polyline's frame, waited on so the GPU's fill (the segment
/// shader) is in the sample.
fn bench_strokes_render(c: &mut Criterion) {
    let mut harness = Harness::new();
    let mut group = c.benchmark_group("strokes_render");
    group.sample_size(30);
    for &kind in STROKE_KINDS {
        for &count in &[1_000usize, 10_000] {
            let mut list = harness.draw_list();
            build_stroke(&mut list, kind, &chart_points(count));
            harness.render_frame_and_wait(&list);
            group.throughput(Throughput::Elements(count as u64));
            group.bench_with_input(BenchmarkId::new(kind, count), &count, |b, _| {
                b.iter(|| harness.render_frame_and_wait(&list));
            });
        }
    }
    group.finish();
}

/// N labelled boxes (a chrome rect and its text), none overlapping, in paint
/// order (box, text, box, text: a run each) or with every box before every
/// text (two runs). The pixels are the same; the gap between the two is what
/// batching non-overlapping draws could save. Most of the 10k grid is off the
/// target.
fn build_labelled_boxes(list: &mut DrawList, count: usize, grouped: bool) {
    let cols = cols_for(count);
    let boxes = |list: &mut DrawList, i: usize| {
        list.chrome_rect(
            grid_rect(i, cols),
            4.0,
            1.0,
            [0.12, 0.15, 0.18, 1.0],
            [0.0, 0.0, 0.0, 0.8],
        );
    };
    let label = |list: &mut DrawList, i: usize| {
        let r = grid_rect(i, cols);
        list.text(TextBlock::new("OK", r.x + 8.0, r.y + 4.0).with_size(14.0));
    };
    if grouped {
        (0..count).for_each(|i| boxes(list, i));
        (0..count).for_each(|i| label(list, i));
    } else {
        for i in 0..count {
            boxes(list, i);
            label(list, i);
        }
    }
}

/// Touching list rows filling the target at `scale`: a background each, in
/// four columns, with a label over it. Neighbouring rows share an edge, so
/// how tight the text box is decides whether a label shares a cell with the
/// next row's background.
fn build_list_rows(list: &mut DrawList, scale: f32) {
    let (w, h) = (W as f32 / scale, H as f32 / scale);
    let (col_w, row_h) = (w / 4.0, 24.0);
    for col in 0..4 {
        for row in 0..(h / row_h).ceil() as usize {
            let r = Rect::new(col as f32 * col_w, row as f32 * row_h, col_w, row_h);
            let shade = if row % 2 == 0 { 0.14 } else { 0.18 };
            list.chrome_rect(r, 0.0, 0.0, [shade, shade, shade + 0.03, 1.0], [0.0; 4]);
            list.text(
                TextBlock::new(format!("Session {col}-{row}"), r.x + 8.0, r.y + 5.0)
                    .with_size(13.0),
            );
        }
    }
}

/// Scatter markers on a 16 px grid over the whole target, as circles, with a
/// short segment in the middle of each gap: many small units that don't
/// overlap (a circle's box reaches 2 px past its radius), alternating keys in
/// the same order cells.
fn build_dense_chart(list: &mut DrawList) {
    let step = 16.0;
    for gy in 0..(H as f32 / step) as usize {
        for gx in 0..(W as f32 / step) as usize {
            let (x, y) = (6.0 + gx as f32 * step, 6.0 + gy as f32 * step);
            list.circle((x, y), 3.0, [0.3, 0.55, 0.85, 1.0]);
            list.line([x + 7.0, y + 8.0], [x + 9.0, y + 8.0], 1.0, [0.6; 4]);
        }
    }
}

/// The cases `bench_batching` draws, each a list built once.
fn batching_cases(harness: &mut Harness) -> Vec<(String, f32, DrawList)> {
    let mut cases = Vec::new();
    for &count in RENDER_COUNTS {
        for grouped in [false, true] {
            let mut list = harness.draw_list();
            build_labelled_boxes(&mut list, count, grouped);
            let kind = if grouped { "grouped" } else { "interleaved" };
            cases.push((format!("{kind}/{count}"), 1.0, list));
        }
    }
    for scale in [1.0, 1.5] {
        let mut list = harness.draw_list();
        build_list_rows(&mut list, scale);
        cases.push((format!("list_rows/x{scale}"), scale, list));
    }
    let mut list = harness.draw_list();
    build_dense_chart(&mut list);
    cases.push(("dense_chart".to_owned(), 1.0, list));
    let mut list = harness.draw_list();
    build_stroke(&mut list, "polyline", &chart_points(10_000));
    cases.push(("polyline/10000".to_owned(), 1.0, list));
    // One soup command of 10k triangles: what bounding soup per triangle
    // costs (the polyline above is segment records, not soup). The box after
    // it makes the soup a paint command; soup recorded last is drawn
    // without being planned.
    let mut list = harness.draw_list();
    let points: Vec<_> = (0..10_000)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 10_000.0;
            (960.0 + 500.0 * a.cos(), 540.0 + 500.0 * a.sin())
        })
        .collect();
    list.filled_polygon(&points, [0.3, 0.55, 0.85, 0.5]);
    list.chrome_rect(
        Rect::new(10.0, 10.0, 40.0, 20.0),
        4.0,
        0.0,
        [1.0; 4],
        [0.0; 4],
    );
    cases.push(("soup_polygon/10000".to_owned(), 1.0, list));
    cases
}

/// Each case drawn batched and in paint order (the identity plan, as before
/// batching), first reporting what the frame did, then timed: the CPU only
/// (encode and submit), and with the GPU's work too.
fn bench_batching(c: &mut Criterion) {
    let mut harness = Harness::new();
    let mut group = c.benchmark_group("batching");
    group.sample_size(30);
    for (name, scale, list) in batching_cases(&mut harness) {
        harness.scale = scale;
        for paint_order in [false, true] {
            harness.ui.set_paint_order(paint_order);
            let path = if paint_order {
                "paint_order"
            } else {
                "batched"
            };
            let stats = harness.encode_and_submit(&list);
            harness
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .expect("failed to wait for the GPU");
            eprintln!(
                "batching/{name}/{path}: primitives={} units_ordered={} paint_runs={} \
                 batches={} draw_calls={} buffer_write_calls={} order_overlap_tests={} \
                 order_cell_visits={}",
                stats.primitives,
                stats.units_ordered,
                stats.paint_runs,
                stats.batches,
                stats.draw_calls,
                stats.buffer_write_calls,
                stats.order_overlap_tests,
                stats.order_cell_visits,
            );
            group.throughput(Throughput::Elements(stats.primitives as u64));
            group.bench_function(BenchmarkId::new(format!("{name}/{path}"), "encode"), |b| {
                b.iter(|| harness.render_frame(&list))
            });
            group.bench_function(BenchmarkId::new(format!("{name}/{path}"), "wait"), |b| {
                b.iter(|| harness.render_frame_and_wait(&list))
            });
        }
    }
    harness.ui.set_paint_order(false);
    harness.scale = 1.0;
    group.finish();
}

criterion_group!(
    benches,
    bench_layer_dispatch,
    bench_drawlist_build,
    bench_shadow_build,
    bench_shadow_render,
    bench_frame_render,
    bench_frame_render_moved,
    bench_target_path,
    bench_render_text_only,
    bench_nine_slice,
    bench_icons,
    bench_primitives_build,
    bench_primitives_render,
    bench_layout,
    bench_measured_layout,
    bench_contextual_measure,
    bench_text_shape,
    bench_interactive_widgets,
    bench_text_input_edit,
    bench_focused_text_input,
    bench_lua_syntax_highlighting,
    bench_scroll_view,
    bench_inspector,
    bench_drag_list,
    bench_list_virtual,
    bench_table,
    bench_ui_context_frame,
    bench_recursive_menu,
    bench_animation,
    bench_charts_build,
    bench_charts_render,
    bench_strokes_build,
    bench_strokes_render,
    bench_batching,
);
criterion_main!(benches);
