//! MSDF text rendering.
//!
//! Shaping and layout go through **cosmic-text** (`crate::shaping`), whose
//! layouts [`TextMeasurer`] and [`TextRenderer`] share through the font system,
//! so a block is shaped once for measuring and drawing. The glyphs are not
//! rasterised by cosmic-text: each is rendered from a **multi-channel
//! signed distance field** ([`crate::render::MsdfGlyphAtlas`]). This gives crisp
//! fill at any size and is the foundation for outline/shadow/glow effects
//! (Teardown `UiTextOutline`/`UiTextShadow` parity) added in later phases.
//!
//! [`TextRenderer`] is self-contained: it owns the MSDF atlas, a linear-sampled
//! `Rgba8Unorm` (NOT sRGB — the texels are distances, not colors) GPU texture, the
//! MSDF pipeline, and its own ortho uniform. [`TextRenderer::render`] lays out each
//! [`TextBlock`], emits one quad per glyph, lazily generates any unseen glyph into
//! the atlas, uploads the atlas if it changed, and draws — all in one call.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use bytemuck::{Pod, Zeroable};
use unicode_segmentation::UnicodeSegmentation;
use wgpu::util::DeviceExt;

use crate::RenderStats;
use crate::layout::Rect;
use crate::render::{AtlasRegion, QUAD_ATTRIBS, QUAD_INDICES, QUAD_VERTS};
#[cfg(feature = "phosphor-icons")]
use crate::render::{DEFAULT_PX_RANGE, IconGlyph, icon_font_snapshot};
use crate::render::{
    FrameArena, GlyphSizing, GlyphTile, MAX_HINTED_PX, MsdfGlyphAtlas, TextContrast, UniformArena,
    ortho_matrix,
};
use crate::shaping::{LayoutSpec, ShapedGlyph, SharedFontSystem};
#[cfg(feature = "phosphor-icons")]
use crate::widgets::IconMsdf;

use cosmic_text::{
    Align as CosmicAlign, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style,
    Weight, Wrap, fontdb,
};

#[path = "text_prep.rs"]
mod prep;
#[cfg(all(test, feature = "bundled-font"))]
pub(crate) use prep::PrepareWork;
pub(crate) use prep::{MsdfCpu, MsdfPrepared};

mod atlas_texture;
mod block;
mod caret;
mod fonts;
mod instance;
mod measure;
mod placement;

use atlas_texture::*;
pub use block::*;
pub use caret::*;
pub use fonts::*;
pub(crate) use instance::*;
pub use measure::*;
pub use placement::*;

const MSDF_SHADER: &str = include_str!("render/ui_msdf.wgsl");

/// Reference EM size (pixels) the icon distance fields are generated at. Higher
/// than the text default (icons are square and may render large in galleries)
/// for crisp scale-up headroom, at a modest atlas cost for the small curated set.
#[cfg(feature = "phosphor-icons")]
const ICON_REF_PX: f32 = 64.0;

/// The MSDF pipeline's per-pass uniform (`Uniforms` in `ui_msdf.wgsl`).
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct MsdfUniforms {
    view_proj: [[f32; 4]; 4],
    /// [`TextContrast::gamma_ratios`].
    gamma_ratios: [f32; 4],
    /// `x`: [`TextContrast::enhanced_contrast`]; the rest is padding.
    contrast: [f32; 4],
}

/// Size of one [`MsdfUniforms`] — one dynamic-offset arena slot.
const UNIFORM_SIZE: u64 = std::mem::size_of::<MsdfUniforms>() as u64;

/// Which atlas an MSDF upload samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MsdfAtlas {
    Glyphs,
    #[cfg(feature = "phosphor-icons")]
    Icons,
}

/// One MSDF run (text or icons) uploaded for drawing: its instances sit in
/// `instances` at `offset`, and the bind groups it samples were captured at
/// upload. Drawn with [`TextRenderer::draw_prepared`] inside a render pass the
/// caller owns, so a whole paint stream can share one pass.
pub(crate) struct PreparedMsdf {
    buffer: wgpu::Buffer,
    offset: u64,
    instances: u32,
    atlas: wgpu::BindGroup,
    uniform: wgpu::BindGroup,
    uniform_offset: u32,
}

/// GPU text renderer: owns the MSDF glyph atlas (and optional Phosphor icon
/// atlas), the shaping font system, and the wgpu pipeline/buffers that draw
/// shaped glyph quads. One instance is created per [`crate::UiRenderer`].
pub struct TextRenderer {
    /// The glyph and icon atlases' pixels (the source of truth their GPU
    /// mirrors copy), the font keys and the font system.
    cpu: MsdfCpu,
    /// Lists' text and icons, prepared and waiting to be uploaded: the first
    /// for lists with no place in the renderer's frame comparison, then one
    /// per place, kept so the next list there can reuse what did not change
    /// (see [`select_prepared`](Self::select_prepared)).
    prepared: Vec<MsdfPrepared>,
    /// The one of `prepared` the next list is prepared into and uploaded from.
    current: usize,

    // The glyph atlas's GPU mirror.
    atlas_bgl: wgpu::BindGroupLayout,
    glyph_gpu: MsdfTextureGpu,

    // The icon atlas's GPU mirror (the icon atlas has its own ref_px). Shares the atlas bind-group layout and the MSDF pipeline
    // with text; only the bound texture (and instance slice) differ.
    #[cfg(feature = "phosphor-icons")]
    icon_gpu: MsdfTextureGpu,

    // Ortho projection (owned, sized from `resize`), one slot per pass: the
    // projection is per pass and `Queue::write_buffer` lands at submit, so passes
    // sharing a slot would all draw with the last pass's matrix. `begin_frame`
    // resets the arena; see `render::uniform_arena`.
    uniform: UniformArena,
    /// The slot `resize` handed this pass. Bound as the dynamic offset.
    uniform_offset: u64,
    /// Logical canvas point projected onto the target's top-left corner; see
    /// [`set_view_origin`](Self::set_view_origin).
    view_origin: [f32; 2],

    pipeline: wgpu::RenderPipeline,
    /// The unit quad every MSDF instance is drawn as (see [`MsdfInstance`]).
    quad_vbo: wgpu::Buffer,
    quad_ibo: wgpu::Buffer,

    /// This frame's instances, run after run, so the text passes of one
    /// submit (e.g. base layer + tooltip layer) read their own and not the
    /// last written. Reset by [`begin_frame`](Self::begin_frame).
    instances: FrameArena,
    /// Buffers `instances` replaced as it grew, kept for the renderer's
    /// lifetime: encoded or submitted passes may still read them.
    retired_buffers: Vec<wgpu::Buffer>,
    /// Buffer writes and growth since [`take_upload_stats`](Self::take_upload_stats)
    /// last asked: only the buffer counters are used.
    upload_stats: RenderStats,

    /// The logical size projected onto the target, exactly as the geometry
    /// pipelines project it: not rounded, so text lands where chrome does at a
    /// size that doesn't divide by the scale factor.
    width: f32,
    height: f32,
    /// Logical → physical ratio, kept from the last [`resize`](Self::resize) so
    /// glyph snapping can round onto the *device* pixel grid rather than the
    /// logical one.
    scale_factor: f32,
    /// How hard glyph origins are pulled onto that grid. See [`GlyphSnap`].
    snap: GlyphSnap,
    /// Generate small text from hinted, size-specific fields. See
    /// [`set_glyph_hinting`](Self::set_glyph_hinting).
    hint: bool,
    /// Coverage correction for the text's colour. See
    /// [`set_text_contrast`](Self::set_text_contrast).
    contrast: TextContrast,
}

impl TextRenderer {
    /// Construct a `TextRenderer` with a fresh shared `FontSystem` (loads system +
    /// bundled fonts). Use [`with_font_system`](Self::with_font_system) to share an
    /// existing one. `format` is the render target's color format.
    ///
    /// Text colours are sRGB-encoded (see [`crate::color`]) and blend in the
    /// target's storage space, so a non-sRGB `format` gives browser-matching
    /// text. [`UiRenderer`](crate::UiRenderer) arranges that for any host
    /// target; a standalone `TextRenderer` on an `*Srgb` target blends in
    /// linear light instead.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let font_system = shared_font_system();
        Self::with_font_system(device, queue, format, font_system)
    }

    /// Construct a `TextRenderer` reusing an existing shared `FontSystem`.
    pub fn with_font_system(
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        font_system: FontSystemHandle,
    ) -> Self {
        let cpu = MsdfCpu::new(font_system);

        // Uniform (group 0): ortho projection, matching the main UI pipelines,
        // plus the text contrast the fragment shader applies. One arena slot per
        // pass, for the same reason as the instance buffer below: several passes
        // share one submit, and a shared slot would let a later pass's values
        // reach the GPU first.
        let uniform = UniformArena::new(
            device,
            "msdf text uniform",
            UNIFORM_SIZE,
            wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        );
        let uniform_bgl = uniform.layout();

        // Atlas texture (group 1): linear filtering, linear (non-sRGB) format.
        // The layout is shared by the text and icon atlas mirrors and the pipeline.
        let atlas_bgl = create_msdf_atlas_bgl(device);
        let glyph_gpu = MsdfTextureGpu::new(device, &atlas_bgl, &cpu.atlas);
        #[cfg(feature = "phosphor-icons")]
        let icon_gpu = MsdfTextureGpu::new(device, &atlas_bgl, &cpu.icon_atlas);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("msdf text shader"),
            source: wgpu::ShaderSource::Wgsl(MSDF_SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("msdf text pipeline layout"),
            bind_group_layouts: &[Some(uniform_bgl), Some(&atlas_bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("msdf text pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_msdf"),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &QUAD_ATTRIBS,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<MsdfInstance>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &MSDF_INSTANCE_ATTRIBS,
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_msdf"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let quad_vbo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("msdf quad vbo"),
            contents: bytemuck::cast_slice(&QUAD_VERTS),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let quad_ibo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("msdf quad ibo"),
            contents: bytemuck::cast_slice(&QUAD_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });
        let instances = FrameArena::new(
            device,
            "msdf instances",
            wgpu::BufferUsages::VERTEX,
            (1024 * std::mem::size_of::<MsdfInstance>()) as u64,
        );

        Self {
            cpu,
            prepared: vec![MsdfPrepared::default()],
            current: 0,
            atlas_bgl,
            glyph_gpu,
            #[cfg(feature = "phosphor-icons")]
            icon_gpu,
            uniform,
            uniform_offset: 0,
            view_origin: [0.0, 0.0],
            pipeline,
            quad_vbo,
            quad_ibo,
            instances,
            retired_buffers: Vec::new(),
            upload_stats: RenderStats::default(),
            width: 1.0,
            height: 1.0,
            scale_factor: 1.0,
            snap: GlyphSnap::default(),
            hint: true,
            contrast: TextContrast::default(),
        }
    }

    /// Get a clone of the shared font system handle.
    ///
    /// Use this to construct a `DrawList` / `TextMeasurer` that shares font state with
    /// this renderer.
    pub fn font_system_handle(&self) -> FontSystemHandle {
        Arc::clone(&self.cpu.font_system)
    }

    /// Update the viewport size used to build the ortho projection, and give this
    /// pass its own uniform slot.
    ///
    /// `width`/`height` are the **physical** render-target pixels; `scale_factor`
    /// is the logical → physical ratio (e.g. 2.0 on Retina). The ortho matrix is
    /// built from the *logical* dimensions (`physical / scale`) so text lands at
    /// the same coordinates as the geometry pipeline, which also projects in
    /// logical space.
    ///
    /// Call this once per pass, before that pass's [`render`](Self::render) /
    /// [`render_icons`](Self::render_icons): the projection is per pass, because two
    /// passes submitted together can target differently sized views and a shared
    /// uniform slot would hand both of them the last matrix written: the
    /// renderer's per-frame uniform arena keeps them apart. `begin_frame` — called once
    /// per frame by [`UiRenderer::begin_frame`](crate::UiRenderer::begin_frame) —
    /// releases the slots for reuse.
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        scale_factor: f32,
    ) {
        let scale = if scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        // Store the logical dimensions — ortho_matrix needs these, not physical.
        self.width = width as f32 / scale;
        self.height = height as f32 / scale;
        // Glyph snapping rounds onto device pixels, so it needs the ratio too.
        self.scale_factor = scale;
        let (slot, grew) = self.uniform.allocate(device);
        let uniforms = MsdfUniforms {
            view_proj: ortho_matrix(self.view_origin, self.width, self.height),
            gamma_ratios: self.contrast.gamma_ratios(),
            contrast: [self.contrast.contrast(), 0.0, 0.0, 0.0],
        };
        let bytes = bytemuck::bytes_of(&uniforms);
        queue.write_buffer(self.uniform.buffer(), slot, bytes);
        self.upload_stats.buffer_reallocations += usize::from(grew);
        self.upload_stats.buffer_write_calls += 1;
        self.upload_stats.buffer_bytes_uploaded += bytes.len() as u64;
        self.uniform_offset = slot;
    }

    /// Project the logical point `(x, y)` onto the target's top-left corner
    /// from the next [`resize`](Self::resize) on, so the pass draws a window of
    /// a larger canvas. [`UiRenderer::set_view_origin`](crate::UiRenderer::set_view_origin)
    /// calls this; set it there rather than here.
    pub fn set_view_origin(&mut self, x: f32, y: f32) {
        self.view_origin = [x, y];
    }

    /// How hard glyph origins are pulled onto the device pixel grid. See
    /// [`GlyphSnap`]; defaults to [`GlyphSnap::Baseline`].
    ///
    /// [`UiRenderer::set_glyph_snap`](crate::UiRenderer::set_glyph_snap) forwards
    /// here; set it there rather than here.
    pub fn set_glyph_snap(&mut self, snap: GlyphSnap) {
        self.snap = snap;
    }

    /// The current glyph snapping mode.
    pub fn glyph_snap(&self) -> GlyphSnap {
        self.snap
    }

    /// The device-pixel grid glyph origins round onto, from the view origin and
    /// the scale factor of the last [`resize`](Self::resize).
    pub(crate) fn pixel_grid(&self) -> PixelGrid {
        PixelGrid::new(self.snap, self.scale_factor, self.view_origin, self.hint)
            .with_target(self.width, self.height)
    }

    /// The font system's generation: it moves on when fonts load or default
    /// families change, which is when shaped text goes stale.
    pub(crate) fn font_generation(&self) -> u64 {
        self.cpu.font_generation()
    }

    /// Generate small text from outlines **hinted** for the size they are drawn
    /// at, instead of from one shared size-independent field. On by default.
    ///
    /// A distance field scales to any size; hinting does not, because it moves
    /// control points onto one pixel grid. So this trades atlas space — one entry
    /// per glyph per distinct device size, up to
    /// [`MAX_HINTED_PX`](crate::render::MAX_HINTED_PX) — for baselines,
    /// x-heights and cap-heights that land on whole pixels instead of near them.
    ///
    /// It needs [`set_glyph_snap`](Self::set_glyph_snap) to be anything but
    /// [`GlyphSnap::Off`]: hinting fits the outline to a grid, and the glyph has
    /// to be placed on that grid for the fit to mean anything. With snapping off
    /// this does nothing.
    pub fn set_glyph_hinting(&mut self, hint: bool) {
        self.hint = hint;
    }

    /// Whether small text is generated from hinted outlines (see
    /// [`set_glyph_hinting`](Self::set_glyph_hinting)).
    pub fn glyph_hinting(&self) -> bool {
        self.hint
    }

    /// How text and icon coverage is corrected for its colour, from the next
    /// [`resize`](Self::resize) on. See [`TextContrast`]; defaults to
    /// [`TextContrast::GPUI`].
    ///
    /// [`UiRenderer::set_text_contrast`](crate::UiRenderer::set_text_contrast)
    /// forwards here; set it there rather than here.
    pub fn set_text_contrast(&mut self, contrast: TextContrast) {
        self.contrast = contrast;
    }

    /// The current text contrast (see
    /// [`set_text_contrast`](Self::set_text_contrast)).
    pub fn text_contrast(&self) -> TextContrast {
        self.contrast
    }

    /// The text glyph atlas's dimensions in pixels, as `(width, height)`: what
    /// the MSDF glyph cache occupies on the GPU (four bytes a pixel).
    pub fn glyph_atlas_size(&self) -> (u32, u32) {
        (self.cpu.atlas.width(), self.cpu.atlas.height())
    }

    /// Reset this frame's bump cursors — the instance buffer and the uniform slots.
    /// Called once per frame (from [`UiRenderer::begin_frame`](crate::UiRenderer::begin_frame)),
    /// *not* once per pass: passes within one submission must keep their own regions,
    /// and only the frame boundary makes those regions reusable.
    pub fn begin_frame(&mut self) {
        self.instances.reset();
        self.upload_stats = RenderStats::default();
        self.uniform.reset();
        self.uniform_offset = 0;
        self.cpu.begin_frame();
        self.glyph_gpu.retired.clear();
        #[cfg(feature = "phosphor-icons")]
        self.icon_gpu.retired.clear();
    }

    /// Let neither atlas grow past `size` square, so a test can fill one with a
    /// few glyphs. Only before anything is drawn.
    #[cfg(all(test, feature = "headless"))]
    pub(crate) fn cap_atlases(&mut self, size: u32) {
        self.cpu.atlas = MsdfGlyphAtlas::new().capped_at(size);
        #[cfg(feature = "phosphor-icons")]
        {
            self.cpu.icon_atlas =
                MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE).capped_at(size);
        }
    }

    /// Bytes of per-frame GPU scratch this renderer is holding: instances plus
    /// uniform slots. Part of `UiRenderer`'s frame-arena accounting.
    pub(crate) fn frame_arena_bytes(&self) -> u64 {
        self.instances.used() + self.uniform.bytes_used()
    }

    /// Drop the text layouts and font metrics shared with the measurers,
    /// forcing every block to be shaped again when next drawn
    /// ([`SharedFontSystem::clear_caches`]). Loading a font through this crate
    /// already does this.
    pub fn clear_shape_cache(&mut self) {
        self.cpu
            .font_system
            .lock()
            .expect("FontSystem poisoned")
            .clear_caches();
    }

    /// Measure text using cosmic-text's shaping/layout path without touching GPU
    /// state: the default face on one line, as
    /// [`TextMeasurer::measure`] with no `max_width` reports it.
    pub fn measure(&mut self, text: &str, font_size: f32) -> (f32, f32) {
        let spec = LayoutSpec::plain(font_size, None);
        if text.is_empty() {
            return (0.0, spec.line_height);
        }
        let mut shared = self.cpu.font_system.lock().expect("FontSystem poisoned");
        shared.layout(&spec, text).size
    }

    /// Pre-generate the printable-ASCII glyph set into the atlas so the first
    /// frame that displays them doesn't hitch. Call once after construction.
    ///
    /// `sizes` are the **logical** font sizes the UI draws at — typically the
    /// handful in your `Theme`. Each is warmed at the current scale factor, so
    /// call this after [`resize`](Self::resize). With hinting on, a glyph has a
    /// separate field per device size (see
    /// [`set_glyph_hinting`](Self::set_glyph_hinting)), which is exactly the
    /// cost this call exists to move off the first frame; pass `&[]` to warm only
    /// the shared scalable field.
    pub fn prewarm_ascii(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, sizes: &[f32]) {
        let ascii: String = (0x20u8..=0x7e).map(|c| c as char).collect();
        // Clone the handle so the guard borrows a local, not `self` (frees `self`
        // for `self.font_key`/`self.cpu.atlas`).
        let fs_handle = Arc::clone(&self.cpu.font_system);
        let mut shared = fs_handle.lock().expect("FontSystem poisoned");
        let fs = shared.font_system();
        let mut buffer = Buffer::new(
            fs,
            Metrics::new(self.cpu.atlas.ref_px(), self.cpu.atlas.ref_px()),
        );
        buffer.set_text(
            &ascii,
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        shape_buffer(&mut buffer, fs);
        // Glyph ids don't depend on size, so one shaping pass feeds every size.
        let grid = self.pixel_grid();
        let sizings: Vec<GlyphSizing> = std::iter::once(GlyphSizing::Scalable)
            .chain(sizes.iter().map(|&size| grid.sizing(size)))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let font_key = self.cpu.font_key(glyph.font_id);
                if let Some(font) = fs.get_font(glyph.font_id, glyph.font_weight) {
                    for &sizing in &sizings {
                        self.cpu
                            .atlas
                            .glyph(font_key, glyph.glyph_id, sizing, font.data());
                    }
                }
            }
        }
        drop(shared);
        self.upload_atlas(device, queue);
    }

    /// Pre-generate an explicit set of icon glyphs so the first frame that
    /// shows one doesn't hitch; glyphs are otherwise generated lazily. Pass the
    /// icons the app actually shows — [`PhosphorIcon::glyph`](crate::render::PhosphorIcon::glyph) for built-in
    /// ones, or glyphs of a font registered with
    /// [`register_icon_font`](crate::render::register_icon_font). Never the
    /// whole Phosphor set: that is ~1,500 MSDF tiles.
    ///
    /// Unresolvable glyphs (unregistered font, or a font id past the end of the
    /// registry) are skipped rather than panicking.
    #[cfg(feature = "phosphor-icons")]
    pub fn prewarm_icon_glyphs(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        glyphs: &[IconGlyph],
    ) {
        let mut fonts = Vec::new();
        icon_font_snapshot(&mut fonts);
        for g in glyphs {
            let Some(data) = fonts.get(g.font.index() as usize) else {
                continue;
            };
            self.cpu.icon_atlas.glyph(
                g.font.index() as u64,
                g.glyph_id,
                GlyphSizing::Scalable,
                data,
            );
        }
        self.icon_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.icon_atlas);
    }

    /// Prepare a list's text for drawing as `commands`, each a range of
    /// `texts` drawn as one paint command, and upload the glyph atlas it grew.
    /// Every glyph is placed before any quad is built, so the uploaded atlas
    /// holds every glyph the commands draw; each command is then uploaded with
    /// [`upload_text_command`](Self::upload_text_command).
    ///
    /// `kept` is `Some` when the selected place holds the last list prepared
    /// there and `texts` keeps every record's place against it; it then says
    /// how each block changed, and only the blocks that did are prepared again
    /// ([`MsdfCpu::refresh_texts`]).
    pub(crate) fn prepare_texts(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texts: &[TextBlock],
        commands: impl IntoIterator<Item = std::ops::Range<u32>>,
        kept: Option<&[crate::render::Change]>,
    ) -> bool {
        let grid = self.pixel_grid();
        let out = &mut self.prepared[self.current];
        let refreshed =
            kept.is_some_and(|changes| self.cpu.refresh_texts(out, grid, texts, changes));
        if !refreshed {
            self.cpu.prepare_texts(out, grid, texts, commands);
        }
        self.upload_atlas(device, queue);
        refreshed
    }

    /// Prepare and upload the next list's text and icons in place `slot` of
    /// the renderer's frame comparison, or, with none, in the one shared by
    /// every list without a place. A place keeps what was prepared in it
    /// until a list is prepared there again.
    pub(crate) fn select_prepared(&mut self, slot: Option<usize>) {
        let index = slot.map_or(0, |slot| slot + 1);
        if self.prepared.len() <= index {
            self.prepared.resize_with(index + 1, MsdfPrepared::default);
        }
        self.current = index;
    }

    /// Prepare a list's MSDF icons for drawing, and upload the icon atlas they
    /// grew; for the same reason as [`prepare_texts`](Self::prepare_texts),
    /// before any quad is built.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn prepare_icons(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        icons: &[IconMsdf],
    ) {
        self.cpu
            .prepare_icons(&mut self.prepared[self.current], icons);
        self.icon_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.icon_atlas);
    }

    /// The text and icons last prepared.
    pub(crate) fn prepared(&self) -> &MsdfPrepared {
        &self.prepared[self.current]
    }

    /// Prepare and render a batch of MSDF icons in a pass of their own. Mirrors
    /// [`render`](Self::render) but builds each quad by fitting-and-centering the
    /// icon's glyph tile into its rect (see `fit_centered`), and binds the icon
    /// atlas instead of the glyph atlas. Shares the pipeline, ortho uniform, and
    /// instance buffer (bump-allocated) with text.
    #[cfg(feature = "phosphor-icons")]
    pub fn render_icons(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        icons: &[IconMsdf],
    ) {
        self.select_prepared(None);
        self.prepare_icons(device, queue, icons);
        if let Some(run) = self.upload_icon_command(device, queue, 0..icons.len() as u32) {
            let mut pass = crate::render::load_pass(encoder, view, "msdf icon pass");
            self.draw_prepared(&mut pass, &run);
        }
    }

    /// Upload the prepared icons `icons` (a range of the list's MSDF icons),
    /// ready for [`draw_prepared`](Self::draw_prepared). `None` when nothing
    /// draws.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn upload_icon_command(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        icons: std::ops::Range<u32>,
    ) -> Option<PreparedMsdf> {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_icon_render").entered();
        let prepared = &self.prepared[self.current];
        let range = prepared.icon_range(icons);
        let instances = &prepared.icon_instances[range.start as usize..range.end as usize];
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, range.len(), MsdfAtlas::Icons)
    }

    /// Upload the prepared text command `index` (in paint order), ready for
    /// [`draw_prepared`](Self::draw_prepared). `None` when nothing draws.
    pub(crate) fn upload_text_command(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index: usize,
    ) -> Option<PreparedMsdf> {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_render").entered();
        let prepared = &self.prepared[self.current];
        let range = prepared.text_commands[index].clone();
        let instances = &prepared.text_instances[range.start as usize..range.end as usize];
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, range.len(), MsdfAtlas::Glyphs)
    }

    /// Upload `instances`, a list's text or icon quads in the order its
    /// batches draw them, sampling `atlas`. `None` when there are none.
    pub(crate) fn upload_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[MsdfInstance],
        atlas: MsdfAtlas,
    ) -> Option<PreparedMsdf> {
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, instances.len(), atlas)
    }

    /// Write `instances` into `buffer` after this frame's earlier runs (so a
    /// run doesn't alias one uploaded earlier in the same submit, which would
    /// read the last write at draw time), returning where they went; nothing
    /// when empty. Takes the fields it writes rather than `self`, so instances
    /// kept in `prepared` can be written without a copy.
    fn write_instances(
        buffer: &mut FrameArena,
        retired: &mut Vec<wgpu::Buffer>,
        stats: &mut RenderStats,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[MsdfInstance],
    ) -> Option<u64> {
        (!instances.is_empty()).then(|| {
            buffer.write(
                device,
                queue,
                bytemuck::cast_slice(instances),
                retired,
                stats,
            )
        })
    }

    /// The run of `instances` instances written at `offset`, sampling `atlas`.
    fn run(&self, offset: Option<u64>, instances: usize, atlas: MsdfAtlas) -> Option<PreparedMsdf> {
        let atlas = match atlas {
            MsdfAtlas::Glyphs => &self.glyph_gpu.bind_group,
            #[cfg(feature = "phosphor-icons")]
            MsdfAtlas::Icons => &self.icon_gpu.bind_group,
        };
        Some(PreparedMsdf {
            buffer: self.instances.buffer().clone(),
            offset: offset?,
            instances: instances as u32,
            atlas: atlas.clone(),
            uniform: self.uniform.bind_group().clone(),
            uniform_offset: self.uniform_offset as u32,
        })
    }

    /// The run of the first `instances` instances of `buffer`, a buffer the
    /// caller keeps, sampling `atlas` under this pass's uniform: nothing is
    /// captured from an earlier frame. `None` when there are none.
    pub(crate) fn run_over(
        &self,
        buffer: &wgpu::Buffer,
        instances: usize,
        atlas: MsdfAtlas,
    ) -> Option<PreparedMsdf> {
        let atlas = match atlas {
            MsdfAtlas::Glyphs => &self.glyph_gpu.bind_group,
            #[cfg(feature = "phosphor-icons")]
            MsdfAtlas::Icons => &self.icon_gpu.bind_group,
        };
        (instances > 0).then(|| PreparedMsdf {
            buffer: buffer.clone(),
            offset: 0,
            instances: instances as u32,
            atlas: atlas.clone(),
            uniform: self.uniform.bind_group().clone(),
            uniform_offset: self.uniform_offset as u32,
        })
    }

    /// Draw instances `instances` of an uploaded run into `pass`.
    pub(crate) fn draw_prepared_range(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        run: &PreparedMsdf,
        instances: std::ops::Range<u32>,
    ) {
        debug_assert!(instances.end <= run.instances, "{instances:?} past the run");
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &run.uniform, &[run.uniform_offset]);
        pass.set_bind_group(1, &run.atlas, &[]);
        pass.set_vertex_buffer(0, self.quad_vbo.slice(..));
        pass.set_vertex_buffer(1, run.buffer.slice(run.offset..));
        pass.set_index_buffer(self.quad_ibo.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, instances);
    }

    /// The buffer writes made, and how often a buffer grew, since this was
    /// last asked (or since [`begin_frame`](Self::begin_frame)): only the
    /// `buffer_*` counters are set.
    pub(crate) fn take_upload_stats(&mut self) -> RenderStats {
        std::mem::take(&mut self.upload_stats)
    }

    /// Draw an uploaded run into `pass`. Everything it binds was captured at
    /// upload, so runs uploaded earlier in the frame stay drawable after the
    /// instance buffer grows.
    pub(crate) fn draw_prepared(&self, pass: &mut wgpu::RenderPass<'_>, run: &PreparedMsdf) {
        self.draw_prepared_range(pass, run, 0..run.instances);
    }

    /// (Re)upload the atlas pixels to the GPU if the CPU atlas changed. Recreates
    /// the texture + bind group when the atlas has grown.
    fn upload_atlas(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_atlas_upload").entered();
        self.glyph_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.atlas);
    }

    /// Prepare and render text in a pass of its own, its blocks drawn as one
    /// command (every shadow, then every glow, then every fill).
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        texts: &[TextBlock],
    ) {
        self.select_prepared(None);
        self.prepare_texts(
            device,
            queue,
            texts,
            std::iter::once(0..texts.len() as u32),
            None,
        );
        if let Some(run) = self.upload_text_command(device, queue, 0) {
            let mut pass = crate::render::load_pass(encoder, view, "msdf text pass");
            self.draw_prepared(&mut pass, &run);
        }
    }
}

#[cfg(test)]
#[path = "text_lookup_tests.rs"]
mod lookup_tests;

#[cfg(test)]
#[path = "text_figures_tests.rs"]
mod figures_tests;

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "phosphor-icons"))]
mod icon_tests;
