//! Headless rendering — turn a [`DrawList`] into pixels without a window.
//!
//! Rendering a frame offscreen and writing it to a PNG is the only way to
//! actually *look* at a UI from a test, a CI job, or an agent that cannot open a
//! window. The recipe is short but has two steps that are easy to get wrong and
//! fail in confusing ways:
//!
//! 1. [`UiRenderer::render`] loads the existing attachment contents
//!    (`LoadOp::Load`) rather than clearing, so a target texture that is never
//!    cleared first renders over uninitialised memory.
//! 2. `copy_texture_to_buffer` requires each row to start on a 256-byte
//!    boundary, so the readback buffer is padded and the padding must be
//!    stripped or the image comes out sheared diagonally.
//!
//! [`capture_draw_list`] and [`capture_layers`] handle both. They need no async
//! runtime — `Device::poll(Maintain::Wait)` is synchronous — so they are always
//! available. Only [`HeadlessGpu`], which creates a device from nothing, needs a
//! blocking executor and lives behind the (default-on) `headless` feature.
//!
//! ```ignore
//! let mut gpu = HeadlessGpu::new().expect("no GPU adapter");
//! let mut list = gpu.draw_list();
//! // ... draw into `list` ...
//! let pixels = gpu.capture(&list, (800, 600));
//! gpu.save_png("test_output/frame.png", &pixels, (800, 600)).unwrap();
//! ```

use std::path::Path;

use crate::color::{ColorSpace, Srgb};
use crate::layer::LayerStack;
use crate::render::UiRenderer;
use crate::widgets::DrawList;

/// Texture format used for offscreen capture. Plain `Rgba8Unorm`, so the
/// renderer draws straight into it (its direct path) and the read-back bytes
/// are the sRGB-encoded colours, blended exactly as a browser would — ready to
/// write as a PNG.
///
/// Its clear value is sRGB-encoded too, and because that never varies every
/// capture below takes an [`Srgb`] rather than a bare `wgpu::Color`: a
/// [`Linear`](crate::color::Linear) built for a window's surface does not
/// compile here.
pub const CAPTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// What [`CAPTURE_FORMAT`] stores.
pub const CAPTURE_SPACE: ColorSpace = ColorSpace::Srgb;

/// Round a row length up to wgpu's 256-byte `bytes_per_row` alignment.
fn padded_bytes_per_row(width: u32) -> u32 {
    (width * 4 + 255) & !255
}

/// Render offscreen with any drawing code and read the result back as
/// tightly-packed RGBA8: makes a [`CAPTURE_FORMAT`] target of `size`, clears it
/// to `clear`, lets `draw` record into it, and copies it out.
///
/// The body of [`capture_draw_list`] / [`capture_layers`], public for pipelines
/// of the caller's own that should be captured the same way. The caller
/// declares any frame boundary (`UiRenderer::begin_frame`) itself, since
/// `draw` holds whatever it borrows.
pub fn capture_with(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: (u32, u32),
    clear: Srgb,
    draw: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView),
) -> Vec<u8> {
    let (width, height) = size;
    assert!(width > 0 && height > 0, "capture size must be non-zero");
    let clear = clear.color();

    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("gameui capture target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: CAPTURE_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());

    let bytes_per_row = padded_bytes_per_row(width);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gameui capture readback"),
        size: (bytes_per_row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gameui capture"),
    });

    // `UiRenderer::render` uses `LoadOp::Load`, so the target must be cleared by
    // a pass of our own first — without this the frame composites over
    // uninitialised memory.
    {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gameui capture clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }

    draw(&mut encoder, &view);

    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| {
        r.expect("failed to map capture readback buffer")
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("failed to wait for the capture readback");
    let data = slice
        .get_mapped_range()
        .expect("failed to read the mapped capture readback buffer");

    // Strip the row padding; without this the image shears diagonally.
    let row_stride = (width * 4) as usize;
    let bpr = bytes_per_row as usize;
    let mut pixels = Vec::with_capacity(row_stride * height as usize);
    for row in 0..height as usize {
        let start = row * bpr;
        pixels.extend_from_slice(&data[start..start + row_stride]);
    }
    pixels
}

/// Render `list` offscreen and read it back as tightly-packed RGBA8
/// (`width * 4` bytes per row, no padding).
///
/// `scale_factor` maps logical to physical pixels; pass `1.0` unless you are
/// reproducing a HiDPI window.
///
/// # Panics
///
/// When `ui` was built for another format than [`CAPTURE_FORMAT`] (its
/// [`color_space`](UiRenderer::color_space) is not [`CAPTURE_SPACE`]).
pub fn capture_draw_list(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ui: &mut UiRenderer,
    list: &DrawList,
    size: (u32, u32),
    scale_factor: f32,
    clear: Srgb,
) -> Vec<u8> {
    check_capture_space(ui);
    ui.begin_frame();
    capture_with(device, queue, size, clear, |encoder, view| {
        ui.render(device, queue, encoder, view, size, scale_factor, list);
    })
}

/// A renderer built for another format than [`CAPTURE_FORMAT`] draws for
/// that format's colour space (an `*Srgb` one through its offscreen layer,
/// composited as linear light), so its colours would come out wrong here
/// and nothing would say so.
fn check_capture_space(ui: &UiRenderer) {
    assert_eq!(
        ui.color_space(),
        CAPTURE_SPACE,
        "a capture needs a renderer built for CAPTURE_FORMAT"
    );
}

/// [`capture_draw_list`] for a whole [`LayerStack`] — base list plus every
/// overlay layer, in z order. Panics as that does.
pub fn capture_layers(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ui: &mut UiRenderer,
    layers: &LayerStack,
    size: (u32, u32),
    scale_factor: f32,
    clear: Srgb,
) -> Vec<u8> {
    check_capture_space(ui);
    ui.begin_frame();
    capture_with(device, queue, size, clear, |encoder, view| {
        ui.render_layers(device, queue, encoder, view, size, scale_factor, layers);
    })
}

/// Write tightly-packed RGBA8 pixels to `path` as a PNG, creating parent
/// directories as needed.
pub fn write_png(path: impl AsRef<Path>, pixels: &[u8], size: (u32, u32)) -> std::io::Result<()> {
    let (width, height) = size;
    let expected = (width as usize) * (height as usize) * 4;
    assert_eq!(
        pixels.len(),
        expected,
        "expected {expected} bytes of RGBA for {width}x{height}, got {}",
        pixels.len()
    );

    let path = path.as_ref();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let img = image::RgbaImage::from_raw(width, height, pixels.to_vec())
        .expect("pixel buffer size already validated");
    img.save(path)
        .map_err(|e| std::io::Error::other(format!("failed to write {}: {e}", path.display())))
}

/// A self-contained offscreen GPU: adapter, device, queue, and a [`UiRenderer`],
/// created without a window.
///
/// This is the one-call path for a test or tool that just wants pixels. Behind
/// the default-on `headless` feature, which pulls in a blocking executor for
/// adapter/device creation — everything else in this module works without it.
#[cfg(feature = "headless")]
pub struct HeadlessGpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    ui: UiRenderer,
    font_system: crate::text::FontSystemHandle,
}

#[cfg(feature = "headless")]
impl HeadlessGpu {
    /// Create an offscreen GPU context, or `None` when no adapter is available
    /// (headless CI without a software rasteriser, for instance).
    ///
    /// Returning `None` rather than panicking lets a test skip cleanly:
    /// `let Some(gpu) = HeadlessGpu::new() else { return };`
    pub fn new() -> Option<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("gameui headless device"),
            ..Default::default()
        }))
        .ok()?;
        let font_system = crate::text::shared_font_system();
        let ui = UiRenderer::new(&device, &queue, CAPTURE_FORMAT, font_system.clone());
        Some(Self {
            device,
            queue,
            ui,
            font_system,
        })
    }

    /// The underlying device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The underlying queue.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// The renderer, for loading sprites/images or registering nine-slices.
    pub fn renderer(&mut self) -> &mut UiRenderer {
        &mut self.ui
    }

    /// A fresh [`DrawList`] sharing this context's font system, so measured text
    /// matches what gets rendered.
    pub fn draw_list(&self) -> DrawList {
        DrawList::with_font_system(self.font_system.clone())
    }

    /// A fresh [`LayerStack`] sharing this context's font system.
    pub fn layer_stack(&self) -> LayerStack {
        LayerStack::with_font_system(self.font_system.clone())
    }

    /// The font system this context's draw lists and renderer share: for
    /// loading fonts, or reading its [`layout_stats`](crate::SharedFontSystem::layout_stats).
    pub fn font_system(&self) -> crate::text::FontSystemHandle {
        self.font_system.clone()
    }

    /// Render `list` and read the pixels back, on a transparent background.
    pub fn capture(&mut self, list: &DrawList, size: (u32, u32)) -> Vec<u8> {
        self.capture_on(list, size, Srgb::TRANSPARENT)
    }

    /// [`capture`](Self::capture) with a logical-to-physical scale factor.
    pub fn capture_scaled(
        &mut self,
        list: &DrawList,
        size: (u32, u32),
        scale_factor: f32,
    ) -> Vec<u8> {
        self.capture_scaled_on(list, size, scale_factor, Srgb::TRANSPARENT)
    }

    /// A theme colour as the clear value for this context's capture target.
    /// The target is always [`CAPTURE_FORMAT`], so the type is known here and
    /// no conversion is needed: `Srgb::new(theme.background)` says the same.
    pub fn clear_color(&self, color: [f32; 4]) -> Srgb {
        Srgb::new(color)
    }

    /// [`capture`](Self::capture) with an explicit clear colour.
    pub fn capture_on(&mut self, list: &DrawList, size: (u32, u32), clear: Srgb) -> Vec<u8> {
        self.capture_scaled_on(list, size, 1.0, clear)
    }

    /// [`capture_scaled`](Self::capture_scaled) with an explicit clear colour.
    pub fn capture_scaled_on(
        &mut self,
        list: &DrawList,
        size: (u32, u32),
        scale_factor: f32,
        clear: Srgb,
    ) -> Vec<u8> {
        capture_draw_list(
            &self.device,
            &self.queue,
            &mut self.ui,
            list,
            size,
            scale_factor,
            clear,
        )
    }

    /// Render a whole [`LayerStack`] and read the pixels back.
    pub fn capture_layers(
        &mut self,
        layers: &LayerStack,
        size: (u32, u32),
        clear: Srgb,
    ) -> Vec<u8> {
        capture_layers(
            &self.device,
            &self.queue,
            &mut self.ui,
            layers,
            size,
            1.0,
            clear,
        )
    }

    /// Render `list` straight to a PNG file.
    pub fn save_png(
        &mut self,
        path: impl AsRef<Path>,
        list: &DrawList,
        size: (u32, u32),
        clear: Srgb,
    ) -> std::io::Result<()> {
        let pixels = self.capture_on(list, size, clear);
        write_png(path, &pixels, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_padding_rounds_up_to_256() {
        assert_eq!(
            padded_bytes_per_row(64),
            256,
            "64px = 256B, already aligned"
        );
        assert_eq!(padded_bytes_per_row(65), 512);
        assert_eq!(padded_bytes_per_row(512), 2048, "512px = 2048B, aligned");
        assert_eq!(padded_bytes_per_row(800), 3328, "800px = 3200B -> 3328B");
    }

    #[test]
    fn write_png_round_trips_pixels() {
        let dir = std::env::temp_dir().join("wgpu_gameui_capture_test");
        let path = dir.join("solid.png");
        let _ = std::fs::remove_file(&path);

        // 2x2 opaque red.
        let pixels: Vec<u8> = std::iter::repeat_n([255u8, 0, 0, 255], 4)
            .flatten()
            .collect();
        write_png(&path, &pixels, (2, 2)).expect("write png");

        let decoded = image::open(&path).expect("read back").to_rgba8();
        assert_eq!(decoded.dimensions(), (2, 2));
        assert_eq!(decoded.as_raw(), &pixels);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    #[should_panic(expected = "expected 16 bytes of RGBA")]
    fn write_png_rejects_a_mismatched_buffer() {
        let path = std::env::temp_dir().join("wgpu_gameui_capture_bad.png");
        write_png(path, &[0u8; 4], (2, 2)).ok();
    }

    /// A renderer whose glyph atlases fill up and drop tiles draws the same
    /// pixels as one with room for every glyph: the layer that needed the room,
    /// the list drawn before it in the same frame, and that list, kept from
    /// frame to frame, once its own tiles have moved.
    #[cfg(all(feature = "headless", feature = "phosphor-icons"))]
    #[test]
    #[ignore = "requires a GPU adapter"]
    fn full_glyph_atlases_draw_what_roomy_ones_do() {
        use crate::TextBlock;
        use crate::layout::Rect;
        use crate::render::PhosphorIcon;

        const SIZE: (u32, u32) = (420, 160);
        let mut full = HeadlessGpu::new().expect("no GPU adapter");
        full.renderer().cap_glyph_atlases(512);
        let mut roomy = HeadlessGpu::new().expect("no GPU adapter");
        let icon = |list: &mut DrawList, n: usize, at: f32, y: f32| {
            let icons = PhosphorIcon::ALL;
            let rect = Rect::new(4.0 + at * 26.0, y, 24.0, 24.0);
            let glyph = icons[n % icons.len()].glyph().expect("a Phosphor glyph");
            list.icon_msdf(rect, glyph, [1.0; 4]);
        };
        for frame in 0..24usize {
            // A page stays for two frames, so what is kept is drawn again too.
            let page = frame / 2;
            let draw = |gpu: &mut HeadlessGpu| {
                let mut layers = gpu.layer_stack();
                let base = layers.base_mut();
                base.text(TextBlock::new("Always here 0123", 4.0, 4.0).with_size(15.0));
                for i in 0..4 {
                    icon(base, i, i as f32, 30.0);
                }
                layers.push_popup(Rect::new(0.0, 60.0, 420.0, 100.0));
                let list = layers.current_mut();
                let text = "ABCDEFGHIJKLMNOPQRSTUVWX";
                list.text(TextBlock::new(text, 4.0, 64.0).with_size(9.0 + page as f32));
                for i in 0..12 {
                    icon(list, 4 + page * 12 + i, i as f32, 100.0);
                }
                layers.pop_layer();
                gpu.capture_layers(&layers, SIZE, Srgb::TRANSPARENT)
            };
            let (a, b) = (draw(&mut full), draw(&mut roomy));
            assert!(b.chunks(4).any(|p| p[3] > 0), "frame {frame} drew nothing");
            // A tile sits elsewhere in the texture, so sampling rounds its own way.
            let worst = a.iter().zip(&b).map(|(x, y)| x.abs_diff(*y)).max();
            assert!(worst <= Some(2), "frame {frame} is off by {worst:?}");
        }
        assert_eq!(full.renderer().glyph_atlas_size(), (512, 512));
        assert!(roomy.renderer().glyph_atlas_size().0 > 512);
    }

    /// A renderer built for a window's `*Srgb` surface is refused, for a
    /// list and for a layer stack; one built for the capture format is not.
    #[cfg(feature = "headless")]
    #[test]
    fn a_capture_refuses_a_renderer_built_for_another_colour_space() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let Some(mut gpu) = HeadlessGpu::new() else {
            return;
        };
        let (device, queue) = (gpu.device().clone(), gpu.queue().clone());
        let mut window = UiRenderer::new(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            gpu.font_system(),
        );
        assert_eq!(window.color_space(), ColorSpace::Linear);
        let list = gpu.draw_list();
        let layers = gpu.layer_stack();
        let refused = |result: std::thread::Result<Vec<u8>>| {
            let panic = result.expect_err("captured through the wrong renderer");
            let message = panic.downcast_ref::<String>().cloned().unwrap_or_default();
            assert!(message.contains("CAPTURE_FORMAT"), "{message}");
        };
        refused(catch_unwind(AssertUnwindSafe(|| {
            capture_draw_list(
                &device,
                &queue,
                &mut window,
                &list,
                (4, 4),
                1.0,
                Srgb::TRANSPARENT,
            )
        })));
        refused(catch_unwind(AssertUnwindSafe(|| {
            capture_layers(
                &device,
                &queue,
                &mut window,
                &layers,
                (4, 4),
                1.0,
                Srgb::TRANSPARENT,
            )
        })));
        assert_eq!(gpu.capture(&list, (4, 4)).len(), 4 * 4 * 4);
        assert_eq!(
            gpu.capture_layers(&layers, (4, 4), Srgb::TRANSPARENT).len(),
            4 * 4 * 4
        );
    }
}
