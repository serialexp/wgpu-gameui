//! Draws a list on an offscreen `Rgba8UnormSrgb` target and reads it back.
//!
//! The usual window surface is an sRGB format, which blends in linear light and
//! which `UiRenderer` composites onto through a layer of its own.
//! `wgpu_gameui::HeadlessGpu` draws on a plain `Rgba8Unorm` target instead, so
//! tests of what a window shows use this one.

use wgpu_gameui::{DrawList, FontSystemHandle, UiRenderer};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Opaque black, for [`SrgbTarget::capture`].
#[allow(dead_code, reason = "some tests clear to a color of their own")]
pub const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// A device, and a renderer for an sRGB target on it.
pub struct SrgbTarget {
    device: wgpu::Device,
    queue: wgpu::Queue,
    font_system: FontSystemHandle,
    pub ui: UiRenderer,
}

impl SrgbTarget {
    /// Panics without a GPU adapter: the tests that use it are ignored by
    /// default, so one that runs was asked for.
    pub fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .expect("no GPU adapter (run under DISPLAY=:0)");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("request device");
        let font_system = wgpu_gameui::shared_font_system();
        let ui = UiRenderer::new(&device, &queue, FORMAT, font_system.clone());
        Self {
            device,
            queue,
            font_system,
            ui,
        }
    }

    /// An empty list that shares the renderer's fonts.
    #[allow(dead_code, reason = "tests without text make their own")]
    pub fn draw_list(&self) -> DrawList {
        DrawList::with_font_system(self.font_system.clone())
    }

    /// Draw `list` as a frame of its own over `clear` (sRGB-encoded), and
    /// return the RGBA pixels, `width * 4` bytes a row.
    pub fn capture(
        &mut self,
        list: &DrawList,
        (width, height): (u32, u32),
        clear: [f32; 4],
    ) -> Vec<u8> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sRGB test target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let row_bytes = width * 4;
        let padded_row_bytes = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sRGB test readback"),
            size: u64::from(padded_row_bytes * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(self.ui.clear_color(clear).color()),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        // One submission = one frame (see `UiRenderer::begin_frame`).
        self.ui.begin_frame();
        self.ui.render(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            (width, height),
            1.0,
            list,
        );
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row_bytes),
                    rows_per_image: Some(height),
                },
            },
            size,
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("failed to wait for the GPU");
        let data = slice
            .get_mapped_range()
            .expect("failed to read the mapped readback buffer");
        let mut pixels = Vec::with_capacity((row_bytes * height) as usize);
        for row in data.chunks_exact(padded_row_bytes as usize) {
            pixels.extend_from_slice(&row[..row_bytes as usize]);
        }
        pixels
    }
}
