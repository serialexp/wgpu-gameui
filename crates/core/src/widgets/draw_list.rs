//! Core drawing types - vertices, draw commands, and the DrawList.

use std::sync::Arc;

use crate::affine::Affine2;
use crate::chrome::{Background, Edge, EdgeWidths, GradientAxis, QuadStyle};
use crate::layout::Rect;
use crate::render::SpriteId;
#[cfg(feature = "phosphor-icons")]
use crate::render::{IconGlyph, PhosphorIcon};
use crate::shadow::{BoxShadow, CornerRadii, ShadowInstance};
use crate::text::{FontHandle, FontSystemHandle, FontVMetrics, TextBlock, TextMeasurer, Underline};
use crate::widgets::stroke::{self, ArcInstance, SegmentInstance, Stroke};

pub(crate) const ANALYTIC_KIND_CHROME: u32 = 0;
pub(crate) const ANALYTIC_KIND_SHADOW: u32 = 1;
pub(crate) const ANALYTIC_KIND_STRIPES: u32 = 2;
pub(crate) const ANALYTIC_KIND_SEGMENT: u32 = 3;
pub(crate) const ANALYTIC_KIND_ARC: u32 = 4;

/// Monotonic source of per-`DrawList` identity. Each `DrawList` gets a unique,
/// never-reused id at construction so the renderer can detect the "freshly
/// constructed every frame" footgun (a per-frame-new list can never warm its
/// text-measure cache — see [`crate::render`]'s stale-list detector).
static NEXT_DRAW_LIST_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Allocate the next unique `DrawList` id.
fn next_draw_list_id() -> u64 {
    NEXT_DRAW_LIST_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// A colored vertex for triangle-based rendering.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// World-space position `[x, y]`.
    pub position: [f32; 2],
    /// RGBA color (tint already applied).
    pub color: [f32; 4],
    /// Clip rect `[x, y, w, h]` (ignored unless `clip_enabled > 0.5`).
    pub clip: [f32; 4],
    /// `1.0` enables `clip`, `0.0` draws unclipped.
    pub clip_enabled: f32,
}

impl Vertex {
    /// Build an unclipped vertex at `(x, y)` with the given color.
    pub fn new(x: f32, y: f32, color: [f32; 4]) -> Self {
        Self {
            position: [x, y],
            color,
            clip: [0.0; 4],
            clip_enabled: 0.0,
        }
    }

    /// Attach a clip rect, enabling clipping for this vertex; `None` leaves it
    /// unclipped.
    pub fn with_clip(mut self, clip: Option<Rect>) -> Self {
        if let Some(clip) = clip {
            self.clip = [clip.x, clip.y, clip.width, clip.height];
            self.clip_enabled = 1.0;
        }
        self
    }
}

/// A textured quad command (e.g. an icon from a texture atlas).
///
/// Carries pre-transformed corners in TL, TR, BR, BL order so rotated/scaled
/// sprites tessellate correctly.
///
/// `sprite` is the resolved atlas handle. When `None`, the renderer falls back
/// to looking up `icon_key` in the atlas at render time (slightly slower; one
/// `HashMap<String, SpriteId>` lookup per icon per frame). Prefer resolving the
/// sprite once at registration via [`DrawList::icon_sprite`].
#[derive(Clone, Debug)]
pub struct IconDraw {
    /// Pre-transformed corners, TL/TR/BR/BL.
    pub corners: [[f32; 2]; 4],
    /// Pre-resolved atlas handle, if known.
    pub sprite: Option<SpriteId>,
    /// Name fallback for late-resolved sprites.
    pub icon_key: String,
    /// Multiplied with sampled atlas color. Default white.
    pub tint: [f32; 4],
    /// Optional clip rect; `None` draws unclipped.
    pub clip: Option<Rect>,
    /// Optional normalized source sub-rect `[u0, v0, u1, v1]` (0..1 within the
    /// sprite) for cropped draws. `None` draws the whole sprite. Resolved
    /// against the atlas region at render time.
    pub src: Option<[f32; 4]>,
    /// Tile-wrap flag: when `true`, `src` is a UV span in *tile units*
    /// (u1/v1 may exceed 1) and the fragment shader repeats the source
    /// region modulo its size, cropping at the draw's edges. Written only by
    /// [`DrawList::image_tiled`].
    pub wrap: bool,
}

/// A single instanced "chrome" rect (button background + border) for the SDF
/// rounded-rect pipeline.
///
/// Field layout matches the per-instance vertex attributes in `ui.wgsl`
/// (`vs_chrome`), so a `&[ChromeInstance]` uploads straight to the instance
/// buffer with no repacking. All geometry is computed in the fragment shader
/// from these values, which is why thousands of identical-shape buttons collapse
/// to one base mesh + N small records instead of re-tessellating ~80 verts each.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ChromeInstance {
    /// Forward affine linear part `[a, b, c, d]`.
    pub linear: [f32; 4],
    /// `[tx, ty, clip_enabled, gradient_x]`: the last is the x of the fill
    /// gradient's unit direction ([`GradientAxis::direction`]).
    pub translation: [f32; 4],
    /// Local-space rect `[x, y, width, height]`.
    pub rect: [f32; 4],
    /// Fill (background) color at the gradient's start edge, tint applied.
    pub bg: [f32; 4],
    /// Fill color at the gradient's end edge; equal to `bg` for a solid fill.
    pub bg2: [f32; 4],
    /// Shared border color, tint applied.
    pub border: [f32; 4],
    /// Outer radii in top-left, top-right, bottom-right, bottom-left order.
    pub radii: [f32; 4],
    /// Inward border widths in top, right, bottom, left order.
    pub widths: [f32; 4],
    /// World-space clip rect `[x, y, width, height]`.
    pub clip: [f32; 4],
    /// Compatibility metadata `[uniform_radius, uniform_width, clip_enabled,
    /// gradient_y]`: the last is the y of the fill gradient's unit direction.
    pub params: [f32; 4],
}

/// A repeating stripe fill for [`DrawList::stripes`]: bands `width` px wide,
/// one every `period` px along `normal`, measured from the rect's top-left
/// corner (moved `offset` px along `normal`). Between the bands nothing is
/// painted. Hatching and dashed lines are stripes; one record draws a whole
/// run of them, in the same GPU draw as the chrome around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stripes {
    /// Across the bands; normalized when drawn.
    pub normal: [f32; 2],
    /// From one band to the next, in px along `normal`.
    pub period: f32,
    /// Each band's width, in px along `normal`.
    pub width: f32,
    /// How far along `normal` the first band starts.
    pub offset: f32,
    /// The bands' color.
    pub color: [f32; 4],
    /// Hard-edged: a pixel is painted fully when its centre is in a band and
    /// not at all otherwise, like a 1 px line drawn without smoothing. For
    /// pixel-aligned hatching; smooth bands stay even when rotated or scaled.
    pub crisp: bool,
}

impl Stripes {
    /// Hard 1 px hatch lines rising left to right (a CSS
    /// `repeating-linear-gradient(135deg, …)` stripe), `step` px apart
    /// horizontally, one through the rect's top-left corner.
    pub fn hatch(step: f32, color: [f32; 4]) -> Self {
        // Across the lines is down and to the right, where `step` apart
        // horizontally is `step / √2` apart. Each band is centred on its line.
        let across = std::f32::consts::FRAC_1_SQRT_2;
        Self {
            normal: [across, across],
            period: step * across,
            width: 1.0,
            offset: -0.5,
            color,
            crisp: true,
        }
    }
}

/// One [`Stripes`] fill as the GPU gets it (see `shade_stripes` in
/// `ui.wgsl`).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct StripeInstance {
    /// Forward affine linear part `[a, b, c, d]`.
    pub linear: [f32; 4],
    /// `[tx, ty, clip_enabled, 0]`.
    pub translation: [f32; 4],
    /// Local-space rect `[x, y, width, height]`.
    pub rect: [f32; 4],
    /// The bands' color, tint applied.
    pub color: [f32; 4],
    /// `[normal_x, normal_y, period, width]`, the normal of unit length.
    pub pattern: [f32; 4],
    /// `[offset, crisp (0 or 1), 0, 0]`.
    pub phase: [f32; 4],
    /// World-space clip rect `[x, y, width, height]`.
    pub clip: [f32; 4],
}

/// One ordered analytic GPU instance. The ten `vec4` payload slots are followed
/// by an explicit integer tag and padding, keeping one upload-ready record for
/// both chrome and shadows without per-frame conversion.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct AnalyticInstance {
    /// Kind-specific payload, uploaded directly as ten `vec4<f32>` attributes.
    pub payload: [[f32; 4]; 10],
    /// Flat shader tag: chrome, shadow, stripes or a stroke segment.
    pub kind: u32,
    /// Explicit alignment padding; keeps the record stride vertex-buffer safe.
    pub padding: [u32; 3],
}

const _: () = assert!(std::mem::size_of::<AnalyticInstance>() == 176);
const _: () = assert!(std::mem::offset_of!(AnalyticInstance, kind) == 160);

impl AnalyticInstance {
    fn chrome(value: ChromeInstance) -> Self {
        Self {
            payload: [
                value.linear,
                value.translation,
                value.rect,
                value.bg,
                value.bg2,
                value.border,
                value.radii,
                value.widths,
                value.clip,
                value.params,
            ],
            kind: ANALYTIC_KIND_CHROME,
            padding: [0; 3],
        }
    }

    fn shadow(value: ShadowInstance) -> Self {
        Self {
            payload: [
                value.linear,
                value.translation,
                value.raster_rect,
                value.shadow_rect,
                value.element_rect,
                value.color,
                value.shadow_radii,
                value.element_radii,
                value.clip,
                value.params,
            ],
            kind: ANALYTIC_KIND_SHADOW,
            padding: [0; 3],
        }
    }

    fn stripes(value: StripeInstance) -> Self {
        Self {
            payload: [
                value.linear,
                value.translation,
                value.rect,
                value.color,
                value.pattern,
                value.phase,
                [0.0; 4],
                [0.0; 4],
                value.clip,
                [0.0; 4],
            ],
            kind: ANALYTIC_KIND_STRIPES,
            padding: [0; 3],
        }
    }

    fn segment(value: SegmentInstance) -> Self {
        Self {
            payload: [
                value.linear,
                value.translation,
                value.ends,
                value.color,
                value.neighbours,
                value.styles,
                value.dash,
                value.phase,
                value.clip,
                [0.0; 4],
            ],
            kind: ANALYTIC_KIND_SEGMENT,
            padding: [0; 3],
        }
    }

    fn arc(value: ArcInstance) -> Self {
        Self {
            payload: [
                value.linear,
                value.translation,
                value.circle,
                value.color,
                value.angles,
                value.styles,
                value.dash,
                value.phase,
                value.clip,
                value.bounds,
            ],
            kind: ANALYTIC_KIND_ARC,
            padding: [0; 3],
        }
    }

    /// Decode this record as chrome, or return `None` for another kind.
    pub fn as_chrome(&self) -> Option<ChromeInstance> {
        (self.kind == ANALYTIC_KIND_CHROME).then(|| ChromeInstance {
            linear: self.payload[0],
            translation: self.payload[1],
            rect: self.payload[2],
            bg: self.payload[3],
            bg2: self.payload[4],
            border: self.payload[5],
            radii: self.payload[6],
            widths: self.payload[7],
            clip: self.payload[8],
            params: self.payload[9],
        })
    }

    /// Decode this record as a shadow, or return `None` for another kind.
    pub fn as_shadow(&self) -> Option<ShadowInstance> {
        (self.kind == ANALYTIC_KIND_SHADOW).then(|| ShadowInstance {
            linear: self.payload[0],
            translation: self.payload[1],
            raster_rect: self.payload[2],
            shadow_rect: self.payload[3],
            element_rect: self.payload[4],
            color: self.payload[5],
            shadow_radii: self.payload[6],
            element_radii: self.payload[7],
            clip: self.payload[8],
            params: self.payload[9],
        })
    }

    /// Decode this record as stripes, or return `None` for another kind.
    pub fn as_stripes(&self) -> Option<StripeInstance> {
        (self.kind == ANALYTIC_KIND_STRIPES).then(|| StripeInstance {
            linear: self.payload[0],
            translation: self.payload[1],
            rect: self.payload[2],
            color: self.payload[3],
            pattern: self.payload[4],
            phase: self.payload[5],
            clip: self.payload[8],
        })
    }

    /// Decode this record as a stroke segment, or return `None` for another
    /// kind.
    pub fn as_segment(&self) -> Option<SegmentInstance> {
        (self.kind == ANALYTIC_KIND_SEGMENT).then(|| SegmentInstance {
            linear: self.payload[0],
            translation: self.payload[1],
            ends: self.payload[2],
            color: self.payload[3],
            neighbours: self.payload[4],
            styles: self.payload[5],
            dash: self.payload[6],
            phase: self.payload[7],
            clip: self.payload[8],
        })
    }

    /// Decode this record as a stroked arc, or return `None` for another kind.
    pub fn as_arc(&self) -> Option<ArcInstance> {
        (self.kind == ANALYTIC_KIND_ARC).then(|| ArcInstance {
            linear: self.payload[0],
            translation: self.payload[1],
            circle: self.payload[2],
            color: self.payload[3],
            angles: self.payload[4],
            styles: self.payload[5],
            dash: self.payload[6],
            phase: self.payload[7],
            clip: self.payload[8],
            bounds: self.payload[9],
        })
    }
}

/// A single instanced circle (filled disc or ring outline) for the SDF circle
/// pipeline.
///
/// Field layout matches the per-instance vertex attributes in `ui.wgsl`
/// (`vs_circle`), so a `&[CircleInstance]` uploads straight to the instance
/// buffer. The fragment computes the disc/ring from a signed distance, so a
/// smooth anti-aliased circle of any size is one base mesh + one small record
/// instead of a re-tessellated 16-64-segment fan every frame.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CircleInstance {
    /// `[center_x, center_y, radius, thickness]` (transform already baked in).
    /// `thickness <= 0` is a filled disc; `> 0` is a ring centered on `radius`.
    pub center: [f32; 4],
    /// Color, tint already applied.
    pub color: [f32; 4],
    /// Clip rect `[x, y, w, h]` (ignored unless `params[0] > 0.5`).
    pub clip: [f32; 4],
    /// `[clip_enabled, _pad, _pad, _pad]`.
    pub params: [f32; 4],
}

/// One entry in a [`DrawList`]'s ordered paint stream: a run of one family's
/// records, in the order the drawing methods recorded them.
///
/// The renderer plans from this stream (`render/draw_plan.rs`): each record
/// keeps its place relative to every earlier record it overlaps (a hover
/// overlay drawn *over* a button, a panel *under* it), and records that
/// don't overlap are grouped into one draw per family and texture. Only a
/// list filled through the public arrays alone has an empty stream; it is
/// drawn family by family, in a fixed order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PaintCmd {
    /// Draw soup index positions `start..end` (absolute into `indices`).
    Soup { indices: std::ops::Range<u32> },
    /// Draw ordered heterogeneous chrome/shadow instances `start..end`.
    Analytic { instances: std::ops::Range<u32> },
    /// Draw circle instances `start..end` (into `circle_instances`).
    Circle { instances: std::ops::Range<u32> },
    /// Draw nine-slice payloads `start..end`.
    NineSlice { draws: std::ops::Range<u32> },
    /// Draw atlas icon/image payloads `start..end`.
    Icon { draws: std::ops::Range<u32> },
    /// Draw MSDF icon payloads `start..end`.
    #[cfg(feature = "phosphor-icons")]
    IconMsdf { draws: std::ops::Range<u32> },
    /// Draw text payloads `start..end`.
    Text { draws: std::ops::Range<u32> },
}

/// Opaque handle to a registered nine-slice resource.
pub type NineSliceId = u32;

/// A nine-slice textured panel draw command.
///
/// Carries the local-space rect plus the affine transform that maps local
/// space to world (screen) space. Tessellation computes the 9 sub-rect
/// corners in local space and runs each through `transform`.
#[derive(Clone, Debug)]
pub struct NineSliceDraw {
    /// Local-space rect (pre-transform).
    pub local: Rect,
    /// Affine to apply to each corner during tessellation.
    pub transform: Affine2,
    /// Pre-resolved nine-slice handle.
    pub nine_slice: Option<NineSliceId>,
    /// Name fallback for late resolution.
    pub texture_key: String,
    /// Multiplied with sampled color. Default white.
    pub tint: [f32; 4],
    /// Optional clip rect; `None` draws unclipped.
    pub clip: Option<Rect>,
}

/// A vector icon drawn through the MSDF icon atlas (Phosphor).
///
/// Like [`NineSliceDraw`], this stores the **local rect + transform** rather than
/// pre-baked corners: the renderer fits-and-centers the glyph tile inside `local`
/// (so placement is bearing-independent) and then transforms the resulting quad
/// corners, giving rotation/scale support for free.
#[cfg(feature = "phosphor-icons")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconMsdf {
    /// Local-space rect (pre-transform) the icon is fit-centered into.
    pub local: Rect,
    /// Affine applied to each fitted quad corner during tessellation.
    pub transform: Affine2,
    /// Glyph resolved at push time — which icon font, and which glyph in it.
    /// Resolving here (rather than at render time) keeps the render pass free of
    /// registry lookups and lets a command outlive the enum it came from.
    pub glyph: IconGlyph,
    /// Multiplied with the sampled field's fill color. Default white.
    pub tint: [f32; 4],
    /// Optional clip rect; `None` draws unclipped.
    pub clip: Option<Rect>,
}

/// Per-buffer element counts — a snapshot of how much geometry a [`DrawList`]
/// held at one instant, or (as a difference of two snapshots) how much a
/// [`DebugScope`] emitted.
///
/// Every geometry buffer on `DrawList` is append-only between [`DrawList::clear`]
/// calls, so a pair of these snapshots delimits a contiguous, stable range in
/// each buffer. That is what lets debug scopes be recorded without touching a
/// single primitive method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrimCounts {
    /// Soup vertices ([`DrawList::vertices`]).
    pub vertices: usize,
    /// Soup indices ([`DrawList::indices`]).
    pub indices: usize,
    /// Text blocks ([`DrawList::texts`]).
    pub texts: usize,
    /// Atlas icon draws ([`DrawList::icons`]).
    pub icons: usize,
    /// Nine-slice draws ([`DrawList::nine_slices`]).
    pub nine_slices: usize,
    /// MSDF vector icon draws ([`DrawList::icons_msdf`]).
    #[cfg(feature = "phosphor-icons")]
    pub icons_msdf: usize,
    /// Instanced chrome rects ([`DrawList::chrome_instances`]).
    pub chrome_instances: usize,
    /// Instanced circles ([`DrawList::circle_instances`]).
    pub circle_instances: usize,
    /// Analytic shadows ([`DrawList::shadow_instances`]).
    pub shadow_instances: usize,
    /// Stripe fills ([`DrawList::stripe_instances`]).
    pub stripe_instances: usize,
    /// Stroke segments ([`DrawList::segment_instances`]).
    pub segment_instances: usize,
    /// Stroked arcs ([`DrawList::arc_instances`]).
    pub arc_instances: usize,
    /// Primitives silently dropped by a non-positive size/radius/thickness
    /// guard. These leave **no trace in any buffer**, so this counter is the
    /// only evidence that an element collapsed — see
    /// [`DrawList::dropped_degenerate`].
    pub dropped_degenerate: usize,
}

impl PrimCounts {
    /// Total number of drawn primitives, counting each soup *triangle* once
    /// (soup vertices are shared, so raw vertex count overstates the work).
    pub fn total(&self) -> usize {
        let soup_tris = self.indices / 3;
        #[cfg(feature = "phosphor-icons")]
        let msdf = self.icons_msdf;
        #[cfg(not(feature = "phosphor-icons"))]
        let msdf = 0;
        soup_tris
            + self.texts
            + self.icons
            + self.nine_slices
            + msdf
            + self.chrome_instances
            + self.circle_instances
            + self.shadow_instances
            + self.stripe_instances
            + self.segment_instances
            + self.arc_instances
    }

    /// Element-wise `self - earlier`, saturating at zero. Use this to turn a
    /// scope's `(start, end)` snapshot pair into "what this scope emitted".
    pub fn since(&self, earlier: PrimCounts) -> PrimCounts {
        PrimCounts {
            vertices: self.vertices.saturating_sub(earlier.vertices),
            indices: self.indices.saturating_sub(earlier.indices),
            texts: self.texts.saturating_sub(earlier.texts),
            icons: self.icons.saturating_sub(earlier.icons),
            nine_slices: self.nine_slices.saturating_sub(earlier.nine_slices),
            #[cfg(feature = "phosphor-icons")]
            icons_msdf: self.icons_msdf.saturating_sub(earlier.icons_msdf),
            chrome_instances: self
                .chrome_instances
                .saturating_sub(earlier.chrome_instances),
            circle_instances: self
                .circle_instances
                .saturating_sub(earlier.circle_instances),
            shadow_instances: self
                .shadow_instances
                .saturating_sub(earlier.shadow_instances),
            stripe_instances: self
                .stripe_instances
                .saturating_sub(earlier.stripe_instances),
            segment_instances: self
                .segment_instances
                .saturating_sub(earlier.segment_instances),
            arc_instances: self.arc_instances.saturating_sub(earlier.arc_instances),
            dropped_degenerate: self
                .dropped_degenerate
                .saturating_sub(earlier.dropped_degenerate),
        }
    }

    /// True when no primitives at all fall in this span.
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }
}

/// A named region of a [`DrawList`], recorded by
/// [`push_debug_scope`](DrawList::push_debug_scope) /
/// [`pop_debug_scope`](DrawList::pop_debug_scope).
///
/// Scopes are pure instrumentation — they emit no geometry and cost nothing
/// unless pushed. Each one owns the contiguous span of primitives emitted
/// between its push and its pop, which is what
/// [`DebugReport`](crate::debug::DebugReport) turns into a named, nested tree
/// of bounding boxes.
///
/// **Widget implementors** should use
/// [`push_debug_scope_rect`](DrawList::push_debug_scope_rect) and declare the
/// `Rect` the widget was handed: without a declared rect a scope's bounds are
/// derived from what it painted, so it can never be found to have overflowed,
/// and a widget that collapsed to nothing is indistinguishable from one that was
/// never drawn. This crate's own widgets all do it, so applications get those
/// checks for free and never supply geometry themselves — for an application, a
/// scope is only ever a label ([`UiContext::debug_scope`](crate::UiContext::debug_scope)).
#[derive(Clone, Debug, PartialEq)]
pub struct DebugScope {
    /// Caller-supplied label, e.g. `"settings_window/ok_button"`.
    pub name: String,
    /// Index of the enclosing scope in [`DrawList::debug_scopes`], if nested.
    pub parent: Option<usize>,
    /// Nesting depth (0 for a top-level scope).
    pub depth: usize,
    /// The box this scope said it would paint into, in **world space** (the
    /// active transform is applied at push time, as [`DrawList::push_clip`]
    /// does). `None` when opened via [`DrawList::push_debug_scope`].
    pub declared: Option<Rect>,
    /// Opened via [`DrawList::push_debug_region`]: drawing nothing is fine.
    pub may_be_empty: bool,
    /// Opened via [`DrawList::push_debug_floating`]: covering its neighbours,
    /// or sticking out of the scope it was opened in, is fine.
    pub floats: bool,
    /// The clip rect in force when the scope was pushed, in world space.
    /// Recorded directly rather than reconstructed from per-primitive clip
    /// data, so it stays correct for primitives that carry no clip of their own.
    pub clip: Option<Rect>,
    /// Buffer lengths when the scope was pushed.
    pub start: PrimCounts,
    /// Buffer lengths when the scope was popped. Equal to `start` until then;
    /// a scope left unpopped at report time is treated as closing at the end of
    /// the list.
    pub end: PrimCounts,
    /// False until [`pop_debug_scope`](DrawList::pop_debug_scope) closes it.
    pub closed: bool,
}

impl DebugScope {
    /// Primitives emitted inside this scope (including nested child scopes).
    pub fn counts(&self) -> PrimCounts {
        self.end.since(self.start)
    }
}

/// Draw list for collecting render commands.
///
/// Owns a transform stack and a tint stack: every primitive method consults
/// the top of both stacks at push time so widgets that already take absolute
/// `Rect`s remain transform-aware without code changes.
pub struct DrawList {
    /// Soup vertex buffer for color-stage geometry.
    pub vertices: Vec<Vertex>,
    /// Triangle indices into `vertices`.
    pub indices: Vec<u32>,
    /// Queued text blocks, rendered by the text pass.
    pub texts: Vec<TextBlock>,
    /// Queued textured-atlas icon draws.
    pub icons: Vec<IconDraw>,
    /// Queued nine-slice panel draws.
    pub nine_slices: Vec<NineSliceDraw>,
    /// MSDF vector icons (Phosphor), rendered by the text renderer's icon pass.
    #[cfg(feature = "phosphor-icons")]
    pub icons_msdf: Vec<IconMsdf>,
    /// Ordered upload-ready chrome and shadow records. Their source-over order
    /// is their vector order, so arbitrary alternation remains one GPU draw.
    pub analytic_instances: Vec<AnalyticInstance>,
    analytic_chrome_count: usize,
    analytic_shadow_count: usize,
    analytic_stripe_count: usize,
    analytic_segment_count: usize,
    analytic_arc_count: usize,
    /// A stroke's cleaned-up points while it is cut into segments; kept so
    /// strokes allocate nothing once warmed up.
    stroke_points: Vec<[f32; 2]>,
    /// Instanced circles (filled discs + ring outlines). Drawn by the circle
    /// SDF pipeline; interleaved with soup/chrome via `DrawList::paint_cmds`.
    pub circle_instances: Vec<CircleInstance>,
    /// Ordered color-stage command stream (soup runs interleaved with chrome
    /// instance runs). Empty unless [`DrawList::chrome_rect`] was used, in which
    /// case the renderer falls back to a single soup draw.
    pub(crate) paint_cmds: Vec<PaintCmd>,
    /// Count of soup index positions already committed to a `Soup` command. Soup
    /// appended after the last command is the implicit trailing run.
    pub(crate) soup_committed_indices: u32,
    pub(crate) text_measurer: TextMeasurer,
    clip_stack: Vec<Rect>,
    /// World-space rects of clips pushed via
    /// [`push_clip_viewport`](DrawList::push_clip_viewport). See
    /// [`viewport_clips`](DrawList::viewport_clips).
    viewport_clips: Vec<Rect>,
    transform_stack: Vec<Affine2>,
    tint_stack: Vec<[f32; 4]>,
    /// Recorded debug scopes, in push order. Empty (and never allocated) unless
    /// [`push_debug_scope`](Self::push_debug_scope) is used, so instrumentation
    /// costs nothing when it is off.
    debug_scopes: Vec<DebugScope>,
    /// Indices into `debug_scopes` for the currently-open scopes.
    debug_scope_stack: Vec<usize>,
    /// Running count of primitives rejected by a non-positive size/radius/
    /// thickness guard. See [`DrawList::dropped_degenerate`].
    dropped_degenerate: u32,
    /// Logged-once flag for "tried to draw rotated text" — glyphon does not
    /// support rotation, so we silently render axis-aligned.
    text_rotation_warned: bool,
    /// The [`selectable`](TextBlock::selectable) blocks drawn so far, as their
    /// key and index into `texts`.
    selectable: Vec<(crate::TextKey, u32)>,
    /// The text selection to paint behind selectable blocks as they are drawn.
    /// Kept by [`clear`](Self::clear): the host sets it each frame.
    text_highlight: Option<crate::TextHighlight>,
    /// The earliest time, in seconds from when it was drawn, that something
    /// drawn here changes on its own (see [`repaint_after`](Self::repaint_after)).
    next_repaint: Option<f32>,
    /// Unique identity (see [`next_draw_list_id`]). Stable for this list's whole
    /// lifetime and never reused; lets the renderer tell a reused list from a
    /// per-frame-fresh one. `clear()` keeps it (the list is the same object).
    id: u64,
    /// A value never given to another list or to this one before, new at each
    /// [`clear`](Self::clear): with the patches since, the list's version (see
    /// [`report_edits`](Self::report_edits)).
    stamp: u64,
    /// What the owner patched since it last said the list may have been drawn
    /// (see [`report_edits`](Self::report_edits)).
    edits: EditLog,
}

impl Default for DrawList {
    fn default() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            texts: Vec::new(),
            icons: Vec::new(),
            nine_slices: Vec::new(),
            #[cfg(feature = "phosphor-icons")]
            icons_msdf: Vec::new(),
            analytic_instances: Vec::new(),
            analytic_chrome_count: 0,
            analytic_shadow_count: 0,
            analytic_stripe_count: 0,
            analytic_segment_count: 0,
            analytic_arc_count: 0,
            stroke_points: Vec::new(),
            circle_instances: Vec::new(),
            paint_cmds: Vec::new(),
            soup_committed_indices: 0,
            text_measurer: TextMeasurer::default(),
            clip_stack: Vec::new(),
            viewport_clips: Vec::new(),
            transform_stack: vec![Affine2::IDENTITY],
            tint_stack: vec![[1.0, 1.0, 1.0, 1.0]],
            debug_scopes: Vec::new(),
            debug_scope_stack: Vec::new(),
            dropped_degenerate: 0,
            text_rotation_warned: false,
            selectable: Vec::new(),
            text_highlight: None,
            next_repaint: None,
            id: next_draw_list_id(),
            stamp: next_draw_list_id(),
            edits: EditLog::default(),
        }
    }
}

impl DrawList {
    /// Create an empty draw list with its own (freshly-scanned) font system.
    /// Prefer [`DrawList::with_font_system`] to share a font system and avoid a
    /// per-instance font-database scan.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a `DrawList` whose measurer shares the given `FontSystem`.
    ///
    /// Use this together with `TextRenderer::font_system_handle()` so measured text
    /// widths match what gets rendered to screen.
    ///
    /// IMPORTANT: this builds every field explicitly rather than via
    /// `..Self::default()`. Struct-update syntax would fully evaluate
    /// `Self::default()` first — which constructs a throwaway
    /// `TextMeasurer::default()` whose `FontSystem::new()` scans the entire
    /// system font database (multiple milliseconds) — only to immediately
    /// overwrite and drop it. Callers that build a `DrawList` per frame would
    /// pay that font-DB scan every frame. Constructing fields directly with the
    /// caller-supplied (shared) font system avoids the wasted scan entirely.
    pub fn with_font_system(font_system: FontSystemHandle) -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
            texts: Vec::new(),
            icons: Vec::new(),
            nine_slices: Vec::new(),
            #[cfg(feature = "phosphor-icons")]
            icons_msdf: Vec::new(),
            analytic_instances: Vec::new(),
            analytic_chrome_count: 0,
            analytic_shadow_count: 0,
            analytic_stripe_count: 0,
            analytic_segment_count: 0,
            analytic_arc_count: 0,
            stroke_points: Vec::new(),
            circle_instances: Vec::new(),
            paint_cmds: Vec::new(),
            soup_committed_indices: 0,
            text_measurer: TextMeasurer::with_font_system(font_system),
            clip_stack: Vec::new(),
            viewport_clips: Vec::new(),
            transform_stack: vec![Affine2::IDENTITY],
            tint_stack: vec![[1.0, 1.0, 1.0, 1.0]],
            debug_scopes: Vec::new(),
            debug_scope_stack: Vec::new(),
            dropped_degenerate: 0,
            text_rotation_warned: false,
            selectable: Vec::new(),
            text_highlight: None,
            next_repaint: None,
            id: next_draw_list_id(),
            stamp: next_draw_list_id(),
            edits: EditLog::default(),
        }
    }

    /// This list's unique, lifetime-stable identity (preserved across
    /// [`clear`](Self::clear)). Two distinct `DrawList`s never share an id, and
    /// ids are never reused — so a caller that builds a fresh `DrawList` every
    /// frame yields a different id each frame, which the renderer uses to flag the
    /// "cache can never warm" footgun.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Clear all queued geometry/commands and reset the clip, transform, tint,
    /// and debug-scope stacks to their base state, ready to reuse for the next
    /// frame. The shared font system / measurer is retained.
    pub fn clear(&mut self) {
        self.debug_scopes.clear();
        self.debug_scope_stack.clear();
        self.dropped_degenerate = 0;
        self.vertices.clear();
        self.indices.clear();
        self.texts.clear();
        self.selectable.clear();
        self.icons.clear();
        self.nine_slices.clear();
        #[cfg(feature = "phosphor-icons")]
        self.icons_msdf.clear();
        self.analytic_instances.clear();
        self.analytic_chrome_count = 0;
        self.analytic_shadow_count = 0;
        self.analytic_stripe_count = 0;
        self.analytic_segment_count = 0;
        self.analytic_arc_count = 0;
        self.circle_instances.clear();
        self.paint_cmds.clear();
        self.soup_committed_indices = 0;
        self.clip_stack.clear();
        self.viewport_clips.clear();
        self.transform_stack.clear();
        self.transform_stack.push(Affine2::IDENTITY);
        self.tint_stack.clear();
        self.tint_stack.push([1.0, 1.0, 1.0, 1.0]);
        self.next_repaint = None;
        self.stamp = next_draw_list_id();
        self.edits.patches = 0;
        self.edits.forget();
    }

    /// Add everything `other` recorded after what this list holds, so that
    /// the result is the list one set of calls would have recorded: `other`'s
    /// calls made on this list after its own. Every record array is extended,
    /// soup indices and paint-run ranges are offset, and runs of one family
    /// that meet are merged as recording merges them.
    ///
    /// This is how a recorded piece of a frame is drawn again without drawing
    /// it: record it once into its own list, then append that list to each
    /// frame's that shows it unchanged (a retained subtree, a panel that did
    /// not change).
    ///
    /// `other`'s records are copied as they are, so it must have been
    /// recorded in this list's space: this list's transform, clip and tint
    /// stacks are not applied to them. Its debug scopes are not copied, and
    /// neither is anything a text highlight would add now, since the
    /// highlight was painted (or not) when `other` was recorded. Its repaint
    /// request is kept: the earlier of the two wins. That request is in
    /// seconds from when `other` was recorded, so a list kept and appended on
    /// later frames asks too late; whatever keeps it should keep the deadline
    /// as a time of its own and ask again with what is left of it.
    pub fn append(&mut self, other: &DrawList) {
        // `other`'s first command flushed whatever soup came before it, which
        // here includes this list's own trailing soup. Soup `other` recorded
        // with no command after it stays the trailing run, as it would have.
        if !other.paint_cmds.is_empty() {
            self.flush_soup();
        }
        let vertex_base = self.vertices.len() as u32;
        let index_base = self.indices.len() as u32;
        let analytic_base = self.analytic_instances.len() as u32;
        let circle_base = self.circle_instances.len() as u32;
        let nine_slice_base = self.nine_slices.len() as u32;
        let icon_base = self.icons.len() as u32;
        #[cfg(feature = "phosphor-icons")]
        let icon_msdf_base = self.icons_msdf.len() as u32;
        let text_base = self.texts.len() as u32;

        self.vertices.extend_from_slice(&other.vertices);
        self.indices
            .extend(other.indices.iter().map(|index| index + vertex_base));
        self.analytic_instances
            .extend_from_slice(&other.analytic_instances);
        self.analytic_chrome_count += other.analytic_chrome_count;
        self.analytic_shadow_count += other.analytic_shadow_count;
        self.analytic_stripe_count += other.analytic_stripe_count;
        self.analytic_segment_count += other.analytic_segment_count;
        self.analytic_arc_count += other.analytic_arc_count;
        self.circle_instances
            .extend_from_slice(&other.circle_instances);
        self.nine_slices.extend_from_slice(&other.nine_slices);
        self.icons.extend_from_slice(&other.icons);
        #[cfg(feature = "phosphor-icons")]
        self.icons_msdf.extend_from_slice(&other.icons_msdf);
        self.texts.extend_from_slice(&other.texts);
        self.selectable.extend(
            other
                .selectable
                .iter()
                .map(|&(key, index)| (key, index + text_base)),
        );
        self.viewport_clips.extend_from_slice(&other.viewport_clips);
        self.dropped_degenerate += other.dropped_degenerate;
        if let Some(seconds) = other.next_repaint {
            self.repaint_after(seconds);
        }

        if other.paint_cmds.is_empty() {
            return;
        }
        let offset = |range: &std::ops::Range<u32>, base: u32| range.start + base..range.end + base;
        for cmd in &other.paint_cmds {
            let cmd = match cmd {
                PaintCmd::Soup { indices } => PaintCmd::Soup {
                    indices: offset(indices, index_base),
                },
                PaintCmd::Analytic { instances } => PaintCmd::Analytic {
                    instances: offset(instances, analytic_base),
                },
                PaintCmd::Circle { instances } => PaintCmd::Circle {
                    instances: offset(instances, circle_base),
                },
                PaintCmd::NineSlice { draws } => PaintCmd::NineSlice {
                    draws: offset(draws, nine_slice_base),
                },
                PaintCmd::Icon { draws } => PaintCmd::Icon {
                    draws: offset(draws, icon_base),
                },
                #[cfg(feature = "phosphor-icons")]
                PaintCmd::IconMsdf { draws } => PaintCmd::IconMsdf {
                    draws: offset(draws, icon_msdf_base),
                },
                PaintCmd::Text { draws } => PaintCmd::Text {
                    draws: offset(draws, text_base),
                },
            };
            self.push_paint_cmd(cmd);
        }
        self.soup_committed_indices = index_base + other.soup_committed_indices;
    }

    /// [`append`](Self::append) `other` moved by `offset` and cut by `clip`:
    /// the list its calls would have recorded, made on this list inside
    /// `push_transform(); translate(offset)` and, when `clip` is `Some`,
    /// `push_clip(clip)`. `offset` and `clip` are in this list's world space,
    /// and the offset applies outside any transform `other`'s calls pushed,
    /// which is what a piece recorded at its own origin needs to be drawn
    /// somewhere else.
    ///
    /// Each record moves the way recording would have placed it: a
    /// translate-only rect with the offset folded into its position, an
    /// affine one through its transform's translation; its clip is moved and
    /// intersected with `clip`, as a nested `push_clip` intersects. Shadows
    /// whose blur box misses the resulting clip are dropped, as recording
    /// drops them, and the paint runs are rebuilt as recording builds them.
    ///
    /// The result is exactly the recorded list when the offset and
    /// coordinates add without rounding (whole pixels on positions that are
    /// fractions of a power of two), and otherwise equal to within the
    /// rounding of a sum taken in another order. Record-time snapping (stroke
    /// edges, underlines) is translation-invariant, so whole-pixel offsets
    /// keep it exact. A clip that shows nothing is stored at the origin, as
    /// [`push_clip`](Self::push_clip) stores one, so it agrees too. One clip is
    /// approximated: a screen-space one (`push_clip_exact`, a
    /// [`TextBlock::clip`] set by the caller) moves with the rest instead of
    /// staying put. A repaint request is copied as
    /// [`append`](Self::append) copies it.
    ///
    /// Records are copied one at a time, so this costs a pass over `other`'s
    /// records; [`append`](Self::append) is the cheaper call when nothing
    /// moves and nothing is cut.
    ///
    /// Returns where the records went, for
    /// [`patch_translated`](Self::patch_translated).
    pub fn append_translated(
        &mut self,
        other: &DrawList,
        offset: [f32; 2],
        clip: Option<Rect>,
    ) -> Placed {
        let at = self.record_counts();
        self.append_translated_records(other, offset, clip);
        let placed_analytic = self.analytic_instances.len() as u32 - at.analytic;
        Placed {
            offset,
            clip,
            at,
            of: other.record_counts(),
            whole: placed_analytic == other.analytic_instances.len() as u32,
        }
    }

    fn append_translated_records(
        &mut self,
        other: &DrawList,
        offset: [f32; 2],
        clip: Option<Rect>,
    ) {
        let place = Placement {
            dx: offset[0],
            dy: offset[1],
            clip,
        };
        let vertex_base = self.vertices.len() as u32;
        let index_base = self.indices.len() as u32;
        let text_base = self.texts.len() as u32;

        self.vertices
            .extend(other.vertices.iter().map(|vertex| place.vertex(*vertex)));
        self.indices
            .extend(other.indices.iter().map(|index| index + vertex_base));
        self.selectable.extend(
            other
                .selectable
                .iter()
                .map(|&(key, index)| (key, index + text_base)),
        );
        self.viewport_clips.extend(
            other
                .viewport_clips
                .iter()
                .filter_map(|&rect| place.clip(Some(rect))),
        );
        self.dropped_degenerate += other.dropped_degenerate;
        if let Some(seconds) = other.next_repaint {
            self.repaint_after(seconds);
        }

        if other.paint_cmds.is_empty() {
            // Filled through the public arrays alone: there is no order to
            // keep, only records to move.
            for record in &other.analytic_instances {
                if let Some(record) = place.analytic(record) {
                    self.push_analytic_record(record);
                }
            }
            self.circle_instances
                .extend(other.circle_instances.iter().map(|c| place.circle(*c)));
            self.nine_slices
                .extend(other.nine_slices.iter().map(|n| place.nine_slice(n)));
            self.icons
                .extend(other.icons.iter().map(|icon| place.icon(icon)));
            #[cfg(feature = "phosphor-icons")]
            self.icons_msdf
                .extend(other.icons_msdf.iter().map(|icon| place.icon_msdf(*icon)));
            self.texts
                .extend(other.texts.iter().map(|text| place.text(text)));
            return;
        }

        // Soup is committed when the next record is drawn, so it is committed
        // here before each record kept, up to the end of the soup `other`
        // drew before it. A dropped shadow commits nothing, so the soup either
        // side of it stays one run, as it would have been recorded.
        let mut soup_end = index_base;
        let ranged = |range: &std::ops::Range<u32>| range.start as usize..range.end as usize;
        for cmd in &other.paint_cmds {
            match cmd {
                PaintCmd::Soup { indices } => soup_end = index_base + indices.end,
                PaintCmd::Analytic { instances } => {
                    // The records kept are stored one after another, so they
                    // are one run however many shadows were dropped; it and
                    // the soup before it are pushed when any is kept.
                    let at = self.analytic_instances.len() as u32;
                    for record in &other.analytic_instances[ranged(instances)] {
                        if let Some(record) = place.analytic(record) {
                            self.push_analytic_record(record);
                        }
                    }
                    let end = self.analytic_instances.len() as u32;
                    if end > at {
                        self.commit_soup(soup_end);
                        self.push_paint_cmd(PaintCmd::Analytic { instances: at..end });
                    }
                }
                PaintCmd::Circle { instances } => {
                    self.commit_soup(soup_end);
                    let at = self.circle_instances.len() as u32;
                    self.circle_instances.extend(
                        other.circle_instances[ranged(instances)]
                            .iter()
                            .map(|c| place.circle(*c)),
                    );
                    let end = self.circle_instances.len() as u32;
                    self.push_paint_cmd(PaintCmd::Circle { instances: at..end });
                }
                PaintCmd::NineSlice { draws } => {
                    self.commit_soup(soup_end);
                    let at = self.nine_slices.len() as u32;
                    self.nine_slices.extend(
                        other.nine_slices[ranged(draws)]
                            .iter()
                            .map(|n| place.nine_slice(n)),
                    );
                    let end = self.nine_slices.len() as u32;
                    self.push_paint_cmd(PaintCmd::NineSlice { draws: at..end });
                }
                PaintCmd::Icon { draws } => {
                    self.commit_soup(soup_end);
                    let at = self.icons.len() as u32;
                    self.icons.extend(
                        other.icons[ranged(draws)]
                            .iter()
                            .map(|icon| place.icon(icon)),
                    );
                    let end = self.icons.len() as u32;
                    self.push_paint_cmd(PaintCmd::Icon { draws: at..end });
                }
                #[cfg(feature = "phosphor-icons")]
                PaintCmd::IconMsdf { draws } => {
                    self.commit_soup(soup_end);
                    let at = self.icons_msdf.len() as u32;
                    self.icons_msdf.extend(
                        other.icons_msdf[ranged(draws)]
                            .iter()
                            .map(|icon| place.icon_msdf(*icon)),
                    );
                    let end = self.icons_msdf.len() as u32;
                    self.push_paint_cmd(PaintCmd::IconMsdf { draws: at..end });
                }
                PaintCmd::Text { draws } => {
                    self.commit_soup(soup_end);
                    let at = self.texts.len() as u32;
                    self.texts.extend(
                        other.texts[ranged(draws)]
                            .iter()
                            .map(|text| place.text(text)),
                    );
                    let end = self.texts.len() as u32;
                    self.push_paint_cmd(PaintCmd::Text { draws: at..end });
                }
            }
        }
    }

    /// Commit the soup up to index position `end` as a run, as
    /// [`flush_soup`](Self::flush_soup) commits all of it.
    fn commit_soup(&mut self, end: u32) {
        if end > self.soup_committed_indices {
            self.push_paint_cmd(PaintCmd::Soup {
                indices: self.soup_committed_indices..end,
            });
            self.soup_committed_indices = end;
        }
    }

    /// Store an analytic record and count it under its kind.
    fn push_analytic_record(&mut self, record: AnalyticInstance) {
        match record.kind {
            ANALYTIC_KIND_CHROME => self.analytic_chrome_count += 1,
            ANALYTIC_KIND_SHADOW => self.analytic_shadow_count += 1,
            ANALYTIC_KIND_STRIPES => self.analytic_stripe_count += 1,
            ANALYTIC_KIND_SEGMENT => self.analytic_segment_count += 1,
            ANALYTIC_KIND_ARC => self.analytic_arc_count += 1,
            kind => unreachable!("unknown analytic kind {kind}"),
        }
        self.analytic_instances.push(record);
    }

    /// What was just drawn changes on its own `seconds` from now (a spinner's
    /// next step, a clock's next second, a scroll still gliding): a host that
    /// only builds frames when something changed builds one by then. The
    /// earliest request wins, and [`clear`](Self::clear) drops them, so a
    /// request lasts the frame that drew it: something no longer drawn stops
    /// asking. Non-finite or negative times count as now.
    pub fn repaint_after(&mut self, seconds: f32) {
        let seconds = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
        self.next_repaint = Some(self.next_repaint.map_or(seconds, |at| at.min(seconds)));
    }

    /// What was just drawn moves every frame (an animation): build the next.
    pub fn animating(&mut self) {
        self.repaint_after(0.0);
    }

    /// The earliest [`repaint_after`](Self::repaint_after) this list was asked
    /// for since it was cleared, in seconds from when it was drawn.
    pub fn next_repaint(&self) -> Option<f32> {
        self.next_repaint
    }

    /// The width and height of `text` as it is drawn in `font` (`None` for the
    /// default sans). Give the font the text is drawn in, which for a widget is
    /// the theme's: in another one the width is wrong.
    ///
    /// Pass `max_width = None` for one unwrapped line, or `Some(w)` to wrap at
    /// `w` and get the height of the lines. To measure a block with more to it
    /// (a weight, a style, tracking), use [`measure_block`](Self::measure_block).
    pub fn measure_text_with_font(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        font: Option<&FontHandle>,
    ) -> (f32, f32) {
        self.text_measurer
            .measure_with_font(text, font_size, max_width, font)
    }

    /// Measure a queued [`TextBlock`] exactly as it will be laid out — font,
    /// weight, style, wrap, and vertical stacking included. See
    /// [`TextMeasurer::measure_block`]; prefer this over
    /// [`measure_text_with_font`](Self::measure_text_with_font), which assumes
    /// normal weight and style.
    pub fn measure_block(&mut self, block: &TextBlock) -> (f32, f32) {
        self.text_measurer.measure_block(block)
    }

    /// Borrow the narrow CPU text-measurement service used by contextual widget
    /// measurement. It shares font state and caches with this draw list.
    pub(crate) fn text_measurer_mut(&mut self) -> &mut TextMeasurer {
        &mut self.text_measurer
    }

    /// The band of real glyph ink a queued [`TextBlock`] paints, as `(top,
    /// bottom)` offsets below its top edge. `None` when it inks nothing.
    ///
    /// See [`TextMeasurer::measure_block_ink`] — this is the *painted* extent,
    /// where [`measure_block`](Self::measure_block) is the *reserved* one, and a
    /// vertically centred label deliberately makes those two disagree.
    pub fn measure_block_ink(&mut self, block: &TextBlock) -> Option<(f32, f32)> {
        self.text_measurer.measure_block_ink(block)
    }

    /// Per-font vertical metrics for optical (cap-height) centring, for the given
    /// font at Normal weight/style in the default line box. Cached per font.
    /// Exposed mainly so debug tooling can draw the band; most callers want
    /// [`Self::vcentered_text_y`]. For a block set in another weight, style or
    /// line height use [`Self::block_vmetrics`].
    pub fn font_vmetrics(&mut self, font: Option<&FontHandle>) -> FontVMetrics {
        self.text_measurer.vmetrics(
            font,
            cosmic_text::Weight::NORMAL,
            cosmic_text::Style::Normal,
        )
    }

    /// Top `y` for a single-line text block of `font_size` so the label `text` is
    /// *optically* centred over the span `[top, top + height]`, using the font's
    /// real metrics.
    ///
    /// This is the font-aware counterpart of [`crate::text::vcentered_line_y`]:
    /// where that centres the em box (ascent+descent, biased low by the empty
    /// descent space), this centres the band the label's visual mass occupies.
    /// Which band that is depends on the text — labels with lowercase letters
    /// centre on the **x-height** body, all-caps/numeric labels on the taller
    /// **cap-height** band, and labels containing **CJK** on the ideographic ink
    /// centre (see [`FontVMetrics::visual_center_ratio`](crate::FontVMetrics::visual_center_ratio)) — so text reads as
    /// centred across scripts and case. Pass the same `font` the block renders
    /// with. Degrades to em-box centring when the metrics are unavailable.
    ///
    /// This form assumes the regular face in the default line box. A block in
    /// a role (bold, italic, its own line height, caps) centres with
    /// [`Self::vcentered_block_y`].
    pub fn vcentered_text_y(
        &mut self,
        top: f32,
        height: f32,
        font_size: f32,
        font: Option<&FontHandle>,
        text: &str,
    ) -> f32 {
        let m = self.font_vmetrics(font);
        top + height / 2.0 - font_size * m.visual_center_ratio(text)
    }

    /// The `y` for a one-line [`TextBlock`] whose **x-height** band is
    /// centred on `cy`, whatever its letters. Unlike
    /// [`vcentered_text_y`](Self::vcentered_text_y), every label in a column
    /// of rows (and a mono meta beside it, measured with its own font) lands
    /// on the same baseline, so capitals and digits don't hop. Pass the same
    /// `font` the block renders with. Regular face, default line box; a styled
    /// block uses [`Self::x_centered_block_y`].
    pub fn x_centered_text_y(&mut self, cy: f32, font_size: f32, font: Option<&FontHandle>) -> f32 {
        let m = self.font_vmetrics(font);
        cy - font_size * m.baseline_ratio + font_size * m.x_ratio * 0.5
    }

    /// The vertical metrics of the face `block` is set in (font, weight and
    /// style), with the baselines in its own line box. See
    /// [`TextMeasurer::block_vmetrics`].
    pub fn block_vmetrics(&mut self, block: &TextBlock) -> FontVMetrics {
        self.text_measurer.block_vmetrics(block)
    }

    /// The top `y` that optically centres the one-line `block` over
    /// `[top, top + height]`, in the face it is set in and on the band of the
    /// content it displays (so a caps role centres on the cap band). See
    /// [`TextMeasurer::vcentered_block_y`].
    pub fn vcentered_block_y(&mut self, block: &TextBlock, top: f32, height: f32) -> f32 {
        self.text_measurer.vcentered_block_y(block, top, height)
    }

    /// The top `y` that puts the one-line `block`'s x-height band on `cy`
    /// whatever its letters, in the face it is set in. See
    /// [`TextMeasurer::x_centered_block_y`].
    pub fn x_centered_block_y(&mut self, block: &TextBlock, cy: f32) -> f32 {
        self.text_measurer.x_centered_block_y(block, cy)
    }

    /// Where the underlines of `runs` (byte ranges of `block`'s content, each
    /// with its colour) go: under the glyphs the block is drawn with, faces
    /// and wrapping included, one segment per line a run crosses. Text an
    /// ellipsis cut off has none.
    ///
    /// Each glyph is looked up among the runs by binary search, so a block
    /// with many underlined runs (a paragraph of links) costs about one pass
    /// over its glyphs. Runs are taken as non-overlapping; where two overlap,
    /// a glyph is underlined once.
    fn underline_segments(
        &mut self,
        block: &TextBlock,
        runs: &mut [(std::ops::Range<usize>, [f32; 4])],
    ) -> Vec<UnderlineSegment> {
        runs.sort_unstable_by_key(|(range, _)| range.start);
        let handle = self.text_measurer.font_system_handle();
        let mut shared = handle.lock().expect("FontSystem poisoned");
        let (layout, _) = shared.resolve(
            &crate::shaping::LayoutSpec::of_block(block),
            &block.content,
            block.prepared.as_ref(),
        );
        // Just below the baseline, so it clears the letter bottoms and sits in
        // the descender zone, at a gap that scales with the size.
        let gap = block.font_size * 0.12;
        let mut segments = Vec::new();
        for line in &layout.lines {
            // This line's segments so far: the run each underlines, and its
            // extent. Few per line, so a linear search finds one again when
            // bidi reordering interleaves them.
            let first = segments.len();
            let mut runs_here: Vec<usize> = Vec::new();
            let glyphs = &layout.glyphs[line.glyphs.start as usize..line.glyphs.end as usize];
            for glyph in glyphs {
                if glyph.byte_start >= layout.shown {
                    continue;
                }
                let byte = glyph.byte_start as usize;
                let Some(run) = runs
                    .partition_point(|(range, _)| range.start <= byte)
                    .checked_sub(1)
                    .filter(|&run| runs[run].0.contains(&byte))
                else {
                    continue;
                };
                let (left, right) = (glyph.cell_x, glyph.cell_x + glyph.advance);
                match runs_here.iter().position(|&seen| seen == run) {
                    Some(at) => {
                        let segment: &mut UnderlineSegment = &mut segments[first + at];
                        let end = (segment.x + segment.width).max(right);
                        segment.x = segment.x.min(left);
                        segment.width = end - segment.x;
                    }
                    None => {
                        runs_here.push(run);
                        segments.push(UnderlineSegment {
                            x: left,
                            y: line.baseline + gap,
                            width: right - left,
                            color: runs[run].1,
                        });
                    }
                }
            }
        }
        segments.retain(|segment| segment.width > 0.0);
        segments
    }

    /// Where a caret can stand in `block`, laid out as [`text`](Self::text)
    /// would draw it now: one [`crate::text::CaretPos`] per cluster boundary,
    /// with its visual line's geometry, relative to the block's origin. What
    /// placing the caret, mapping a click to a byte, moving between lines and
    /// line-relative Home/End read. Kept with the layout the block is drawn
    /// with, so asking again, or drawing the block, shapes nothing.
    pub fn caret_layout(&mut self, block: &TextBlock) -> Arc<[crate::text::CaretPos]> {
        let content = span_content(block);
        let content = content.as_deref().unwrap_or(&block.content);
        let scale = self.text_scale();
        let spec = scaled_spec(block, scale);
        let carets = self.shared_layouts(|shared| {
            shared.resolve_carets(&spec, content, block.prepared.as_ref())
        });
        if scale == 1.0 {
            return carets;
        }
        carets
            .iter()
            .map(|c| crate::text::CaretPos {
                x: c.x / scale,
                line_top: c.line_top / scale,
                line_height: c.line_height / scale,
                ..*c
            })
            .collect()
    }

    /// `block`'s glyphs in visual order, laid out as [`text`](Self::text)
    /// would draw it now, relative to the block's origin: what
    /// [`crate::text::selection_rects`] and
    /// [`crate::text::visual_caret_neighbor`] read for right-to-left text.
    /// Kept with the layout, like [`caret_layout`](Self::caret_layout).
    pub fn visual_layout(&mut self, block: &TextBlock) -> Arc<[crate::text::VisualGlyph]> {
        let content = span_content(block);
        let content = content.as_deref().unwrap_or(&block.content);
        let scale = self.text_scale();
        let spec = scaled_spec(block, scale);
        let glyphs = self.shared_layouts(|shared| {
            shared.resolve_visual(&spec, content, block.prepared.as_ref())
        });
        if scale == 1.0 {
            return glyphs;
        }
        glyphs
            .iter()
            .map(|g| crate::text::VisualGlyph {
                x: g.x / scale,
                w: g.w / scale,
                line_top: g.line_top / scale,
                line_height: g.line_height / scale,
                ..*g
            })
            .collect()
    }

    /// Run `f` on the font system's kept layouts, locked only while it runs.
    fn shared_layouts<T>(&self, f: impl FnOnce(&mut crate::shaping::SharedFontSystem) -> T) -> T {
        let handle = self.text_measurer.font_system_handle();
        let mut shared = handle.lock().expect("FontSystem poisoned");
        f(&mut shared)
    }

    /// The scale text drawn now is laid out at: the current transform's
    /// (the geometric mean of its axes), or 1 when that is 1 or degenerate.
    fn text_scale(&self) -> f32 {
        let scale = self.current_transform().uniform_scale();
        if scale > 0.0 && (scale - 1.0).abs() > 1e-6 {
            scale
        } else {
            1.0
        }
    }

    // ---- Debug scopes ----

    /// Current buffer lengths, as a [`PrimCounts`] snapshot.
    pub fn prim_counts(&self) -> PrimCounts {
        PrimCounts {
            vertices: self.vertices.len(),
            indices: self.indices.len(),
            texts: self.texts.len(),
            icons: self.icons.len(),
            nine_slices: self.nine_slices.len(),
            #[cfg(feature = "phosphor-icons")]
            icons_msdf: self.icons_msdf.len(),
            chrome_instances: self.analytic_chrome_count,
            circle_instances: self.circle_instances.len(),
            shadow_instances: self.analytic_shadow_count,
            stripe_instances: self.analytic_stripe_count,
            segment_instances: self.analytic_segment_count,
            arc_instances: self.analytic_arc_count,
            dropped_degenerate: self.dropped_degenerate as usize,
        }
    }

    /// Open a named debug scope. Everything drawn until the matching
    /// [`pop_debug_scope`](Self::pop_debug_scope) is attributed to `name` in the
    /// [`DebugReport`](crate::debug::DebugReport).
    ///
    /// Emits no geometry and does not affect rendering in any way. Scopes nest.
    ///
    /// This is the labelling form. If you are **implementing a widget**, use
    /// [`push_debug_scope_rect`](Self::push_debug_scope_rect) instead and declare
    /// the `Rect` you were handed.
    pub fn push_debug_scope(&mut self, name: impl Into<String>) {
        self.open_debug_scope(name.into(), None, false, false);
    }

    /// Open a named debug scope declaring the box it was allocated — **the entry
    /// point for widget implementors**.
    ///
    /// Pass the `Rect` the widget received from layout (or, for a widget that
    /// stores its own geometry, the rect it derives from its fields). That is the
    /// one fact the draw list cannot recover on its own: it records what was
    /// painted, never what was assigned. Declaring it is what lets the report
    /// tell "painted outside its box" and "drew nothing at all" apart from a
    /// region that simply had little to draw.
    ///
    /// Applications never need this — every widget in this crate declares its
    /// own allocation, so a caller only ever supplies a *label* via
    /// [`push_debug_scope`](Self::push_debug_scope). Downstream custom widgets
    /// should call this for the same reason the built-ins do.
    ///
    /// `rect` is in local space and transformed to its world-space AABB by the
    /// active transform, matching [`push_clip`](Self::push_clip).
    pub fn push_debug_scope_rect(&mut self, name: impl Into<String>, rect: Rect) {
        let world = self.current_transform().transform_rect_aabb(rect);
        self.open_debug_scope(name.into(), Some(world), false, false);
    }

    /// [`push_debug_scope_rect`](Self::push_debug_scope_rect) for a widget
    /// that may rightly draw nothing in its box: a drag handle that is only a
    /// place to press, a list with no rows, the viewport around content the
    /// caller draws. The report still says when it paints outside `rect`, but
    /// not when it stays empty.
    pub fn push_debug_region(&mut self, name: impl Into<String>, rect: Rect) {
        let world = self.current_transform().transform_rect_aabb(rect);
        self.open_debug_scope(name.into(), Some(world), true, false);
    }

    /// [`push_debug_scope_rect`](Self::push_debug_scope_rect) for something
    /// that floats over what is there: a movable window, the tip over a
    /// pointer. The report doesn't call covering a neighbour an overlap, nor
    /// count it as painting outside the scope it was opened in. It still says
    /// when it paints outside its own `rect`.
    pub fn push_debug_floating(&mut self, name: impl Into<String>, rect: Rect) {
        let world = self.current_transform().transform_rect_aabb(rect);
        self.open_debug_scope(name.into(), Some(world), false, true);
    }

    fn open_debug_scope(
        &mut self,
        name: String,
        declared: Option<Rect>,
        may_be_empty: bool,
        floats: bool,
    ) {
        let start = self.prim_counts();
        let parent = self.debug_scope_stack.last().copied();
        let depth = self.debug_scope_stack.len();
        let index = self.debug_scopes.len();
        self.debug_scopes.push(DebugScope {
            name,
            parent,
            depth,
            declared,
            may_be_empty,
            floats,
            clip: self.current_clip(),
            start,
            end: start,
            closed: false,
        });
        self.debug_scope_stack.push(index);
    }

    /// Close the innermost open debug scope. No-op when none is open, so an
    /// unbalanced pop cannot corrupt the record (it just loses attribution).
    pub fn pop_debug_scope(&mut self) {
        let Some(index) = self.debug_scope_stack.pop() else {
            return;
        };
        let end = self.prim_counts();
        let scope = &mut self.debug_scopes[index];
        scope.end = end;
        scope.closed = true;
    }

    /// All debug scopes recorded on this list, in push order. Parent indices in
    /// [`DebugScope::parent`] refer into this slice.
    pub fn debug_scopes(&self) -> &[DebugScope] {
        &self.debug_scopes
    }

    /// How many primitives were rejected by a non-positive size, radius, or
    /// thickness guard since the last [`clear`](Self::clear).
    ///
    /// This is the crate's only signal for a whole class of layout bug. Every
    /// primitive returns early on a degenerate rect — `quad` bails on
    /// `width <= 0.0`, and so on — which means an element whose size was
    /// computed as, say, `rect.width - padding * 2.0` and came out negative
    /// **vanishes leaving nothing at all in any buffer**. No amount of
    /// inspecting the geometry can distinguish that from an element that was
    /// never meant to be drawn; a non-zero count here can.
    ///
    /// Note that a legitimately hidden element (an `if` that chose not to draw)
    /// does *not* increment this — only one that asked to draw something
    /// impossible.
    pub fn dropped_degenerate(&self) -> u32 {
        self.dropped_degenerate
    }

    /// Number of debug scopes currently open. Callers that scope by depth (as
    /// [`UiContext`](crate::UiContext) does) snapshot this and
    /// [`truncate_debug_scopes`](Self::truncate_debug_scopes) back to it.
    pub fn debug_scope_depth(&self) -> usize {
        self.debug_scope_stack.len()
    }

    /// Close open debug scopes until only `depth` remain (no-op if already at
    /// or below `depth`).
    pub fn truncate_debug_scopes(&mut self, depth: usize) {
        while self.debug_scope_stack.len() > depth {
            self.pop_debug_scope();
        }
    }

    // ---- Clip stack ----

    /// Push a clipping rectangle. Nested clips are intersected with the current clip.
    ///
    /// A clip that shows nothing (the intersection is empty, or `rect` has no
    /// area) is stored as `Rect(0, 0, 0, 0)`, wherever it would have been: so
    /// it is the same clip however it was reached, which is what lets a list
    /// placed under a clip with [`append_translated`](Self::append_translated)
    /// equal the same calls recorded under it.
    ///
    /// **Note:** when the active transform has rotation or shear, the rect is
    /// transformed to its AABB before being intersected; clipping is therefore
    /// approximate (over-clips along the diagonal) under rotation. Document the
    /// limitation rather than silently drawing wrong.
    pub fn push_clip(&mut self, rect: Rect) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            log::warn!(
                "push_clip: degenerate input rect ({w:.1}×{h:.1} at ({x:.0},{y:.0})) — \
                 all content under this clip will be invisible. Check that the \
                 widget's padding doesn't exceed its size.",
                w = rect.width,
                h = rect.height,
                x = rect.x,
                y = rect.y,
            );
        }
        let world_rect = self.current_transform().transform_rect_aabb(rect);
        let clip = match self.current_clip() {
            Some(current) => current.intersection(world_rect),
            None => shows_something(world_rect),
        };
        self.clip_stack.push(clip.unwrap_or(NO_CLIP_AREA));
    }

    /// Push a clipping rectangle **without** intersecting the parent clip — the
    /// new clip *replaces* whatever was active (Teardown's `UiClipRect`/`UiWindow`
    /// with `inherit = false`). The rect is still transformed to its world-space
    /// AABB by the active transform, with the same rotation caveat as
    /// [`push_clip`](Self::push_clip).
    pub fn push_clip_exact(&mut self, rect: Rect) {
        let world_rect = self.current_transform().transform_rect_aabb(rect);
        self.clip_stack.push(world_rect);
    }

    /// Push a clip that is a **viewport**: a deliberately small window onto
    /// content that is expected to be larger than it — a scroll view, a
    /// dropdown's option list, a horizontally-scrolled text field.
    ///
    /// Geometrically identical to [`push_clip`](Self::push_clip). The only
    /// difference is intent, and intent is exactly what the debug report cannot
    /// infer: a clip that removes an element entirely is a layout bug when the
    /// clip is a hard boundary (a window, a panel) and *the whole point* when it
    /// is a viewport. Recording which is which is what lets
    /// [`DebugReport`](crate::debug::DebugReport) flag the first and stay quiet
    /// about the second.
    ///
    /// The recorded rect is the effective (already intersected, world-space)
    /// clip, and the marking is sticky for the subtree: anything drawn while
    /// this clip is active — including under further nested clips — counts as
    /// living inside a viewport.
    pub fn push_clip_viewport(&mut self, rect: Rect) {
        self.push_clip(rect);
        if let Some(clip) = self.current_clip() {
            self.viewport_clips.push(clip);
        }
    }

    /// Effective world-space rects of every viewport clip pushed this frame, in
    /// push order. Read by the debug report; see
    /// [`push_clip_viewport`](Self::push_clip_viewport).
    pub fn viewport_clips(&self) -> &[Rect] {
        &self.viewport_clips
    }

    /// Pop the current clipping rectangle.
    pub fn pop_clip(&mut self) {
        self.clip_stack.pop();
    }

    /// Number of clips currently on the stack. Used to scope clips to a
    /// push/pop frame (record the depth on push, [`truncate_clip`](Self::truncate_clip) back on pop).
    pub fn clip_len(&self) -> usize {
        self.clip_stack.len()
    }

    /// Drop clips until the stack is `len` deep (no-op if already ≤ `len`).
    pub fn truncate_clip(&mut self, len: usize) {
        self.clip_stack.truncate(len);
    }

    /// Return the active clipping rectangle (in world / screen space).
    pub fn current_clip(&self) -> Option<Rect> {
        self.clip_stack.last().copied()
    }

    // ---- Transform stack ----

    /// Push the current transform onto the stack (the new top is a clone of
    /// the old top, matching Teardown's `UiPush`).
    pub fn push_transform(&mut self) {
        let top = *self.transform_stack.last().unwrap_or(&Affine2::IDENTITY);
        self.transform_stack.push(top);
    }

    /// Pop the top transform. Refuses to pop below 1 entry (the implicit
    /// identity at the base of the stack).
    pub fn pop_transform(&mut self) {
        if self.transform_stack.len() > 1 {
            self.transform_stack.pop();
        }
    }

    /// Return the current (top) transform.
    pub fn current_transform(&self) -> Affine2 {
        *self.transform_stack.last().unwrap_or(&Affine2::IDENTITY)
    }

    /// Post-multiply the current transform by a translation.
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.compose_top(&Affine2::translation(dx, dy));
    }

    /// Post-multiply the current transform by a rotation about the local origin.
    pub fn rotate(&mut self, angle_radians: f32) {
        self.compose_top(&Affine2::rotation(angle_radians));
    }

    /// Post-multiply the current transform by a non-uniform scale.
    pub fn scale(&mut self, sx: f32, sy: f32) {
        self.compose_top(&Affine2::scale(sx, sy));
    }

    fn compose_top(&mut self, m: &Affine2) {
        if let Some(top) = self.transform_stack.last_mut() {
            *top = top.compose(m);
        }
    }

    // ---- Tint stack ----

    /// Push the current tint onto the stack (clone of top).
    pub fn push_tint(&mut self) {
        let top = *self.tint_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
        self.tint_stack.push(top);
    }

    /// Pop the top tint. Refuses to pop below 1 entry.
    pub fn pop_tint(&mut self) {
        if self.tint_stack.len() > 1 {
            self.tint_stack.pop();
        }
    }

    /// Replace the current tint (Teardown's `UiColor` semantics).
    pub fn set_tint(&mut self, rgba: [f32; 4]) {
        if let Some(top) = self.tint_stack.last_mut() {
            *top = rgba;
        }
    }

    /// Multiply the current tint by `rgba` (Teardown's `UiColorFilter` semantics).
    pub fn multiply_tint(&mut self, rgba: [f32; 4]) {
        if let Some(top) = self.tint_stack.last_mut() {
            top[0] *= rgba[0];
            top[1] *= rgba[1];
            top[2] *= rgba[2];
            top[3] *= rgba[3];
        }
    }

    /// Return the current (top) tint.
    pub fn current_tint(&self) -> [f32; 4] {
        *self.tint_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0])
    }

    /// Combine an input color with the current tint.
    fn apply_tint(&self, color: [f32; 4]) -> [f32; 4] {
        let t = self.current_tint();
        [
            color[0] * t[0],
            color[1] * t[1],
            color[2] * t[2],
            color[3] * t[3],
        ]
    }

    /// Build a colored vertex by transforming local position through the current
    /// affine and multiplying the input color by the current tint.
    fn vertex(&self, x: f32, y: f32, color: [f32; 4]) -> Vertex {
        let world = self.current_transform().transform_point([x, y]);
        let tinted = self.apply_tint(color);
        Vertex::new(world[0], world[1], tinted).with_clip(self.current_clip())
    }

    // ---- Primitives ----

    /// Add a single triangle.
    pub fn triangle(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), color: [f32; 4]) {
        let base = self.vertices.len() as u32;
        self.vertices.push(self.vertex(p0.0, p0.1, color));
        self.vertices.push(self.vertex(p1.0, p1.1, color));
        self.vertices.push(self.vertex(p2.0, p2.1, color));
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// Add a single triangle with a distinct color per corner, in `p0`, `p1`,
    /// `p2` order — the GPU interpolates linearly across the face. Like
    /// [`Self::quad_gradient`], this reproduces any *linear* color ramp over
    /// the triangle exactly (used for fills whose alpha follows an axis, e.g.
    /// the curve editor's under-curve fade). Always soup geometry.
    pub fn triangle_gradient(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        c0: [f32; 4],
        c1: [f32; 4],
        c2: [f32; 4],
    ) {
        let base = self.vertices.len() as u32;
        self.vertices.push(self.vertex(p0.0, p0.1, c0));
        self.vertices.push(self.vertex(p1.0, p1.1, c1));
        self.vertices.push(self.vertex(p2.0, p2.1, c2));
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// Add a triangle strip through `corners` (each a position and its
    /// colour): every corner after the first two makes a triangle with the
    /// two before it, so neighbouring triangles share their corners — an
    /// area under a line, or a ribbon, at two corners a step rather than six.
    /// Like [`Self::triangle_gradient`], each face reproduces a linear colour
    /// ramp exactly. Fewer than three corners draw nothing. Always soup
    /// geometry.
    pub fn triangle_strip(&mut self, corners: impl IntoIterator<Item = ((f32, f32), [f32; 4])>) {
        let base = self.vertices.len();
        for ((x, y), color) in corners {
            let vertex = self.vertex(x, y, color);
            self.vertices.push(vertex);
        }
        let count = self.vertices.len() - base;
        if count < 3 {
            self.vertices.truncate(base);
            return;
        }
        let base = base as u32;
        for i in 0..count as u32 - 2 {
            self.indices
                .extend_from_slice(&[base + i, base + i + 1, base + i + 2]);
        }
    }

    /// Add a filled rectangle.
    ///
    /// Fast path (translation-only transform): records a single fill-only SDF
    /// chrome instance (radius 0) instead of two soup triangles — so thousands of
    /// rects collapse to small per-instance records the renderer rasterizes,
    /// with no per-frame soup re-tessellation/re-upload. Under any rotation/scale/
    /// shear it falls back to soup geometry (`DrawList::quad_soup`) so the rect
    /// still transforms correctly.
    pub fn quad(&mut self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) {
        if width <= 0.0 || height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        if self.current_transform().is_translate_only() {
            self.fill_rect_instance(Rect::new(x, y, width, height), 0.0, color);
        } else {
            self.quad_soup(x, y, width, height, color);
        }
    }

    /// Tessellate a filled rectangle into the vertex soup (2 triangles, 4
    /// vertices). The fallback path for [`DrawList::quad`] under non-translation
    /// transforms, and the building block for the other soup primitives.
    fn quad_soup(&mut self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) {
        let x0 = x;
        let y0 = y;
        let x1 = x + width;
        let y1 = y + height;
        let base = self.vertices.len() as u32;

        self.vertices.push(self.vertex(x0, y0, color));
        self.vertices.push(self.vertex(x1, y0, color));
        self.vertices.push(self.vertex(x1, y1, color));
        self.vertices.push(self.vertex(x0, y1, color));
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
    }

    /// Add a filled rectangle with a distinct color per corner, in
    /// `[top_left, top_right, bottom_right, bottom_left]` order — the GPU
    /// interpolates linearly across the two triangles, giving a gradient fill
    /// (used by the color picker's SV square / hue / alpha bars).
    ///
    /// Always soup geometry (a gradient can't use the instanced-chrome fast
    /// path), and like `quad_soup` it honors the current
    /// transform + tint via `vertex`. No-op on non-positive size.
    pub fn quad_gradient(&mut self, rect: Rect, colors: [[f32; 4]; 4]) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        let x0 = rect.x;
        let y0 = rect.y;
        let x1 = rect.x + rect.width;
        let y1 = rect.y + rect.height;
        let base = self.vertices.len() as u32;

        // Same winding as `quad_soup`: TL, TR, BR, BL.
        self.vertices.push(self.vertex(x0, y0, colors[0]));
        self.vertices.push(self.vertex(x1, y0, colors[1]));
        self.vertices.push(self.vertex(x1, y1, colors[2]));
        self.vertices.push(self.vertex(x0, y1, colors[3]));
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
    }

    /// Fill `rect` with a linear gradient from `start` to `end` along `axis`
    /// ([`GradientAxis::Angle`] takes CSS degrees), spanning the rect as a
    /// [`Background::LinearGradient`] does.
    ///
    /// Exact for any angle: a linear color ramp is an affine function of
    /// position, which the GPU's bilinear corner interpolation reproduces
    /// precisely — so this is just [`quad_gradient`](Self::quad_gradient) with
    /// each corner's colour taken from where it falls along `axis`. No-op on
    /// non-positive size.
    pub fn linear_gradient(
        &mut self,
        rect: Rect,
        start: [f32; 4],
        end: [f32; 4],
        axis: GradientAxis,
    ) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        let size = [rect.width, rect.height];
        // TL, TR, BR, BL, in the rect's own space.
        let corners = [[0.0, 0.0], [rect.width, 0.0], size, [0.0, rect.height]];
        let colors = corners.map(|corner| lerp_color(start, end, axis.position(corner, size)));
        self.quad_gradient(rect, colors);
    }

    /// Fill `rect` with a horizontal gradient (`left` edge → `right` edge).
    pub fn horizontal_gradient(&mut self, rect: Rect, left: [f32; 4], right: [f32; 4]) {
        self.quad_gradient(rect, [left, right, right, left]);
    }

    /// Fill `rect` with a vertical gradient (`top` edge → `bottom` edge).
    pub fn vertical_gradient(&mut self, rect: Rect, top: [f32; 4], bottom: [f32; 4]) {
        self.quad_gradient(rect, [top, top, bottom, bottom]);
    }

    /// Fill `rect` with a radial gradient: `inner` at the center fading to
    /// `outer` toward the edges, as a triangle fan of `segments` wedges (clamped
    /// to ≥ 3). The fan radius reaches the rect's farthest corner so the whole
    /// rect is filled, and the geometry is clipped to `rect`. Honors the current
    /// transform/tint/clip like the other soup primitives. No-op on non-positive
    /// size.
    ///
    /// The fade is circular (equal in x and y), so for a non-square rect the
    /// iso-color rings are circles centered in the rect, not ellipses.
    pub fn radial_gradient(&mut self, rect: Rect, inner: [f32; 4], outer: [f32; 4], segments: u32) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        let segments = segments.max(3);
        let cx = rect.x + rect.width * 0.5;
        let cy = rect.y + rect.height * 0.5;
        // Circumradius whose inscribed circle (apothem) still reaches the
        // farthest corner, so the N-gon fully covers the rect before clipping.
        let half_diag = (rect.width * rect.width + rect.height * rect.height).sqrt() * 0.5;
        let r = half_diag / (std::f32::consts::PI / segments as f32).cos();

        self.push_clip(rect);
        let base = self.vertices.len() as u32;
        self.vertices.push(self.vertex(cx, cy, inner));
        for i in 0..segments {
            let theta = std::f32::consts::TAU * (i as f32) / (segments as f32);
            let (s, c) = theta.sin_cos();
            self.vertices
                .push(self.vertex(cx + r * c, cy + r * s, outer));
        }
        for i in 0..segments {
            let a = base + 1 + i;
            let b = base + 1 + ((i + 1) % segments);
            self.indices.extend_from_slice(&[base, a, b]);
        }
        self.pop_clip();
    }

    /// A straight line `thickness` px wide with flat (butt) ends: one
    /// [`stroke_line`](Self::stroke_line) with [`Stroke::new`].
    pub fn line(&mut self, p0: [f32; 2], p1: [f32; 2], thickness: f32, color: [f32; 4]) {
        self.stroke_line(p0, p1, &Stroke::new(thickness), color);
    }

    /// A straight line drawn with `stroke` (its caps and dashes).
    pub fn stroke_line(&mut self, p0: [f32; 2], p1: [f32; 2], stroke: &Stroke, color: [f32; 4]) {
        self.stroke_points_through(&[p0, p1], false, stroke, color);
    }

    /// An open polyline through `points`, drawn with `stroke`: its joins at
    /// the corners, its caps at the two ends, its dashes running on round the
    /// corners. A translucent stroke covers each pixel once, corners included.
    pub fn stroke_polyline(&mut self, points: &[[f32; 2]], stroke: &Stroke, color: [f32; 4]) {
        self.stroke_points_through(points, false, stroke, color);
    }

    /// A closed outline through `points`, the last joined back to the first.
    pub fn stroke_closed(&mut self, points: &[[f32; 2]], stroke: &Stroke, color: [f32; 4]) {
        self.stroke_points_through(points, true, stroke, color);
    }

    /// Record a stroke as one analytic segment instance per segment, in the
    /// ordered stream with the chrome around it: smooth at any angle, scale
    /// and DPR, and crisp when it is a whole number of px wide on the pixel
    /// grid. See [`Stroke`] for what fewer than two distinct points or a bad
    /// width do (they count as [`dropped_degenerate`](Self::dropped_degenerate)).
    fn stroke_points_through(
        &mut self,
        points: &[[f32; 2]],
        closed: bool,
        stroke: &Stroke,
        color: [f32; 4],
    ) {
        let paint = stroke::Paint {
            transform: self.current_transform(),
            color: self.apply_tint(color),
            clip: self.current_clip().map(|c| [c.x, c.y, c.width, c.height]),
        };
        let first = self.analytic_instances.len();
        let mut scratch = std::mem::take(&mut self.stroke_points);
        let instances = &mut self.analytic_instances;
        let built =
            stroke::build_segments(points, closed, stroke, paint, &mut scratch, |segment| {
                instances.push(AnalyticInstance::segment(segment))
            });
        self.stroke_points = scratch;
        match built {
            Ok(()) => {}
            Err(stroke::Skip::Degenerate) => {
                self.dropped_degenerate += 1;
                return;
            }
            Err(stroke::Skip::Invisible) => return,
        }
        let end = self.analytic_instances.len();
        self.analytic_segment_count += end - first;
        // The records are already in place, after any soup drawn before them:
        // commit that soup first so paint order holds.
        self.flush_soup();
        self.push_paint_cmd(PaintCmd::Analytic {
            instances: first as u32..end as u32,
        });
    }

    /// An arc of the circle at `center` with `radius`, drawn with `stroke`
    /// (its width centred on the circle, its caps at the two ends, its dashes
    /// along the arc). Angles are radians from +x, turning clockwise on
    /// screen: the arc runs `sweep` from `start`, a negative `sweep` turning
    /// the other way and a whole turn or more drawing a ring with no ends.
    /// One analytic record however long the arc, smooth under any transform;
    /// a butt-capped arc as wide as a band is an annular wedge. A bad radius,
    /// width, angle or transform counts as
    /// [`dropped_degenerate`](Self::dropped_degenerate).
    pub fn stroke_arc(
        &mut self,
        center: [f32; 2],
        radius: f32,
        start: f32,
        sweep: f32,
        stroke: &Stroke,
        color: [f32; 4],
    ) {
        let paint = stroke::Paint {
            transform: self.current_transform(),
            color: self.apply_tint(color),
            clip: self.current_clip().map(|c| [c.x, c.y, c.width, c.height]),
        };
        let spec = stroke::ArcSpec {
            center,
            radius,
            start,
            sweep,
        };
        let arc = match stroke::build_arc(spec, stroke, paint) {
            Ok(arc) => arc,
            Err(stroke::Skip::Degenerate) => {
                self.dropped_degenerate += 1;
                return;
            }
            Err(stroke::Skip::Invisible) => return,
        };
        self.flush_soup();
        let first = self.analytic_instances.len() as u32;
        self.push_analytic_record(AnalyticInstance::arc(arc));
        self.push_paint_cmd(PaintCmd::Analytic {
            instances: first..first + 1,
        });
    }

    /// Add a rounded rectangle as one fill-only SDF instance: the shader clamps
    /// the radius and anti-aliases the edges. The instance carries the full
    /// current transform, so a rotated or scaled rounded rect stays smooth.
    pub fn rounded_rect(&mut self, rect: Rect, radius: f32, color: [f32; 4]) {
        if radius <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
            self.quad(rect.x, rect.y, rect.width, rect.height, color);
            return;
        }
        self.fill_rect_instance(rect, radius, color);
    }

    /// Add a filled convex polygon using fan triangulation from centroid.
    /// Points should be in order (clockwise or counter-clockwise).
    pub fn filled_polygon(&mut self, points: &[(f32, f32)], color: [f32; 4]) {
        if points.len() < 3 {
            return;
        }

        // Calculate centroid
        let mut cx = 0.0;
        let mut cy = 0.0;
        for &(x, y) in points {
            cx += x;
            cy += y;
        }
        cx /= points.len() as f32;
        cy /= points.len() as f32;

        // Fan triangulation: create triangle from centroid to each edge
        for i in 0..points.len() {
            let p0 = points[i];
            let p1 = points[(i + 1) % points.len()];
            self.triangle((cx, cy), p0, p1, color);
        }
    }

    /// Add a rectangle outline of the given `thickness`, drawn flush *inside*
    /// `rect` (the outer edge of the border coincides with `rect`, the border
    /// grows inward). Mirrors Teardown's `UiRectOutline(w, h, thickness)`.
    ///
    /// Drawn as one outline-only SDF instance (radius 0, transparent fill) that
    /// carries the full current transform, so rotation/scale/clip/tint all
    /// apply. An over-thick border fills the rect instead of inverting.
    pub fn rect_outline(&mut self, rect: Rect, thickness: f32, color: [f32; 4]) {
        if thickness <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        self.stroke_rect_instance(rect, 0.0, thickness, color);
    }

    /// Add a rounded-rectangle outline of the given `thickness`, tracing the
    /// same boundary as [`DrawList::rounded_rect`] (outer edge flush with
    /// `rect`, border grows inward). Mirrors Teardown's
    /// `UiRoundedRectOutline(w, h, radius, thickness)`.
    pub fn rounded_rect_outline(
        &mut self,
        rect: Rect,
        radius: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        if thickness <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        if radius <= 0.0 {
            self.rect_outline(rect, thickness, color);
            return;
        }

        // One outline-only SDF instance (rounded, transparent fill). The shader
        // clamps radius and thickness; the instance carries the full current
        // transform, so a rotated or scaled outline stays smooth.
        self.stroke_rect_instance(rect, radius, thickness, color);
    }

    /// Add a 1 px dashed outline flush inside `rect`: `dash` px on, `dash`
    /// px off, starting at each side's top/left end (a CSS `1px dashed`
    /// border). Drop zones and empty slots use it: an outline marks a place
    /// without covering what is under it.
    pub fn dashed_rect_outline(&mut self, rect: Rect, dash: f32, color: [f32; 4]) {
        if dash <= 0.0 || rect.width < 1.0 || rect.height < 1.0 {
            self.dropped_degenerate += 1;
            return;
        }
        self.dashed_hline(rect.x, rect.y, rect.width, dash, dash, color);
        self.dashed_hline(rect.x, rect.bottom() - 1.0, rect.width, dash, dash, color);
        // The sides start one period down so their first dash doesn't paint
        // over the corner pixel the top edge already covered.
        let top = rect.y + dash * 2.0;
        let side = Rect::new(rect.x, top, 1.0, rect.bottom() - 1.0 - top);
        if side.height > 0.0 {
            let stripes = Stripes {
                normal: [0.0, 1.0],
                period: dash * 2.0,
                width: dash,
                offset: 0.0,
                color,
                crisp: false,
            };
            self.stripes(side, stripes);
            self.stripes(
                Rect {
                    x: rect.right() - 1.0,
                    ..side
                },
                stripes,
            );
        }
    }

    /// Add a 1 px dashed line `width` long from `(x, y)`: `dash` px on, `gap`
    /// px off, starting with a dash at `x`. One record, however long.
    pub fn dashed_hline(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        dash: f32,
        gap: f32,
        color: [f32; 4],
    ) {
        self.stripes(
            Rect::new(x, y, width, 1.0),
            Stripes {
                normal: [1.0, 0.0],
                period: dash + gap,
                width: dash,
                offset: 0.0,
                color,
                crisp: false,
            },
        );
    }

    /// Fill `rect` with 1 px hatch lines rising left to right (a CSS
    /// `repeating-linear-gradient(135deg, …)` stripe), `step` px apart
    /// horizontally. The texture of empty slots and placeholders.
    ///
    /// The lines sit a whole number of steps from the corner of the box half
    /// a pixel inside `rect`, though they paint to `rect`'s edges. One
    /// [`Stripes`] record, however large the area.
    pub fn hatch(&mut self, rect: Rect, step: f32, color: [f32; 4]) {
        // That box's corner is half a pixel along both axes from `rect`'s:
        // 1/√2 px across the lines.
        let stripes = Stripes::hatch(step, color);
        let offset = stripes.offset + std::f32::consts::FRAC_1_SQRT_2;
        self.stripes(rect, Stripes { offset, ..stripes });
    }

    /// Fill `rect` with `stripes` (see [`Stripes`]): one analytic record,
    /// drawn with the chrome around it, so stripes cost no draw call of
    /// their own however many bands they paint.
    pub fn stripes(&mut self, rect: Rect, stripes: Stripes) {
        let m = self.current_transform();
        let [nx, ny] = stripes.normal;
        let length = (nx * nx + ny * ny).sqrt();
        let values = [
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            stripes.period,
            stripes.width,
            stripes.offset,
            length,
            m.a,
            m.b,
            m.c,
            m.d,
            m.tx,
            m.ty,
        ];
        if rect.is_empty()
            || stripes.period <= 0.0
            || stripes.width <= 0.0
            || length <= f32::EPSILON
            || values
                .iter()
                .chain(&stripes.color)
                .any(|value| !value.is_finite())
            || m.try_inverse().is_none()
        {
            self.dropped_degenerate += 1;
            return;
        }
        let current_clip = self.current_clip();
        self.flush_soup();
        let (clip, clip_enabled) = current_clip
            .map(|c| ([c.x, c.y, c.width, c.height], 1.0))
            .unwrap_or(([0.0; 4], 0.0));
        let translate_only = m.is_translate_only();
        let instance = StripeInstance {
            linear: if translate_only {
                [1.0, 0.0, 0.0, 1.0]
            } else {
                [m.a, m.b, m.c, m.d]
            },
            translation: if translate_only {
                [0.0, 0.0, clip_enabled, 0.0]
            } else {
                [m.tx, m.ty, clip_enabled, 0.0]
            },
            rect: if translate_only {
                [rect.x + m.tx, rect.y + m.ty, rect.width, rect.height]
            } else {
                [rect.x, rect.y, rect.width, rect.height]
            },
            color: self.apply_tint(stripes.color),
            pattern: [nx / length, ny / length, stripes.period, stripes.width],
            phase: [stripes.offset, f32::from(u8::from(stripes.crisp)), 0.0, 0.0],
            clip,
        };
        let idx = self.analytic_instances.len() as u32;
        self.analytic_instances
            .push(AnalyticInstance::stripes(instance));
        self.analytic_stripe_count += 1;
        self.push_paint_cmd(PaintCmd::Analytic {
            instances: idx..idx + 1,
        });
    }

    /// Draw a rounded-rect chrome panel. This compatibility wrapper records one
    /// full-affine composable quad with uniform radii and border widths.
    pub fn chrome_rect(
        &mut self,
        rect: Rect,
        radius: f32,
        thickness: f32,
        bg: [f32; 4],
        border: [f32; 4],
    ) {
        self.chrome_rect_gradient(rect, radius, thickness, bg, bg, border);
    }

    /// Draw vertically graded rounded chrome. This compatibility wrapper uses
    /// the composable quad instance path.
    pub fn chrome_rect_gradient(
        &mut self,
        rect: Rect,
        radius: f32,
        thickness: f32,
        bg: [f32; 4],
        bg2: [f32; 4],
        border: [f32; 4],
    ) {
        self.push_chrome_instance(
            rect,
            Background::LinearGradient {
                start: bg,
                end: bg2,
                axis: GradientAxis::Vertical,
            },
            EdgeWidths::uniform(thickness),
            border,
            CornerRadii::uniform(radius),
        );
    }

    /// Paint a background and border as one fixed-size retained chrome instance.
    pub fn paint_quad(&mut self, rect: Rect, style: QuadStyle) {
        self.push_chrome_instance(
            rect,
            style.background,
            style.border_widths,
            style.border_color,
            style.corner_radii,
        );
    }

    /// Paint only a quad background, retaining its per-corner outer shape.
    pub fn paint_quad_background(
        &mut self,
        rect: Rect,
        background: Background,
        corner_radii: CornerRadii,
    ) {
        self.push_chrome_instance(
            rect,
            background,
            EdgeWidths::default(),
            [0.0; 4],
            corner_radii,
        );
    }

    /// Paint a [`Background`] as opaque triangle-soup geometry (no SDF
    /// antialiasing).  Use for shell chrome surfaces that tile edge-to-edge
    /// and must produce fully opaque pixels at every boundary.
    ///
    /// Unlike [`paint_quad_background`](Self::paint_quad_background) this
    /// bypasses the instanced SDF rounded-rect pipeline entirely — corner
    /// radii are not supported (shell rects are axis-aligned rectangles).
    pub fn paint_background_opaque(&mut self, rect: Rect, background: Background) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        match background {
            Background::Solid(color) => {
                self.quad_gradient(rect, [color, color, color, color]);
            }
            Background::LinearGradient { start, end, axis } => {
                self.linear_gradient(rect, start, end, axis);
            }
        }
    }

    /// Paint only an inward-growing quad border.
    pub fn paint_quad_border(
        &mut self,
        rect: Rect,
        widths: EdgeWidths,
        color: [f32; 4],
        corner_radii: CornerRadii,
    ) {
        self.push_chrome_instance(
            rect,
            Background::Solid([color[0], color[1], color[2], 0.0]),
            widths,
            color,
            corner_radii,
        );
    }

    /// Paint one structural line flush inside `edge` of `rect`.
    pub fn edge_line(&mut self, rect: Rect, edge: Edge, thickness: f32, color: [f32; 4]) {
        if thickness <= 0.0 || !thickness.is_finite() {
            self.dropped_degenerate += 1;
            return;
        }
        let line = match edge {
            Edge::Top => Rect::new(rect.x, rect.y, rect.width, thickness.min(rect.height)),
            Edge::Right => Rect::new(
                rect.right() - thickness.min(rect.width),
                rect.y,
                thickness.min(rect.width),
                rect.height,
            ),
            Edge::Bottom => Rect::new(
                rect.x,
                rect.bottom() - thickness.min(rect.height),
                rect.width,
                thickness.min(rect.height),
            ),
            Edge::Left => Rect::new(rect.x, rect.y, thickness.min(rect.width), rect.height),
        };
        self.quad(line.x, line.y, line.width, line.height, color);
    }

    /// Paint a grid of `grid.0` columns × `grid.1` rows of square `dot`-px
    /// dots, `pitch` px apart centre to centre, top-left at `origin`: the
    /// grip on drag handles and draggable rows. Returns the grid's box.
    pub fn dot_grid(
        &mut self,
        origin: [f32; 2],
        grid: (u32, u32),
        dot: f32,
        pitch: f32,
        color: [f32; 4],
    ) -> Rect {
        let (cols, rows) = grid;
        for r in 0..rows {
            for c in 0..cols {
                let x = origin[0] + c as f32 * pitch;
                let y = origin[1] + r as f32 * pitch;
                self.quad(x, y, dot, dot, color);
            }
        }
        let span = |n: u32| {
            if n == 0 {
                0.0
            } else {
                (n - 1) as f32 * pitch + dot
            }
        };
        Rect::new(origin[0], origin[1], span(cols), span(rows))
    }

    fn push_chrome_instance(
        &mut self,
        rect: Rect,
        background: Background,
        widths: EdgeWidths,
        border: [f32; 4],
        radii: CornerRadii,
    ) {
        let m = self.current_transform();
        let mut values = [0.0; 30];
        values[..4].copy_from_slice(&[rect.x, rect.y, rect.width, rect.height]);
        values[4..8].copy_from_slice(&widths.as_array());
        values[8..12].copy_from_slice(&radii.as_array());
        values[12..16].copy_from_slice(&border);
        values[16..22].copy_from_slice(&[m.a, m.b, m.c, m.d, m.tx, m.ty]);
        let (bg, bg2, [gradient_x, gradient_y]) = match background {
            Background::Solid(color) => (color, color, GradientAxis::Vertical.direction()),
            Background::LinearGradient { start, end, axis } => (start, end, axis.direction()),
        };
        values[22..26].copy_from_slice(&bg);
        values[26..30].copy_from_slice(&bg2);
        if rect.is_empty()
            || values.iter().any(|value| !value.is_finite())
            || m.try_inverse().is_none()
        {
            self.dropped_degenerate += 1;
            return;
        }

        let current_clip = self.current_clip();
        self.flush_soup();
        let (clip, clip_enabled) = current_clip
            .map(|c| ([c.x, c.y, c.width, c.height], 1.0))
            .unwrap_or(([0.0; 4], 0.0));
        let instance = ChromeInstance {
            linear: if m.is_translate_only() {
                [1.0, 0.0, 0.0, 1.0]
            } else {
                [m.a, m.b, m.c, m.d]
            },
            translation: if m.is_translate_only() {
                [0.0, 0.0, clip_enabled, gradient_x]
            } else {
                [m.tx, m.ty, clip_enabled, gradient_x]
            },
            rect: if m.is_translate_only() {
                [rect.x + m.tx, rect.y + m.ty, rect.width, rect.height]
            } else {
                [rect.x, rect.y, rect.width, rect.height]
            },
            bg: self.apply_tint(bg),
            bg2: self.apply_tint(bg2),
            border: self.apply_tint(border),
            radii: normalize_shadow_radii(
                radii.as_array().map(|r| r.max(0.0)),
                rect.width,
                rect.height,
            ),
            widths: widths.as_array().map(|width| width.max(0.0)),
            clip,
            params: [
                radii.top_left.max(0.0),
                widths.top.max(0.0),
                clip_enabled,
                gradient_y,
            ],
        };
        let idx = self.analytic_instances.len() as u32;
        self.analytic_instances
            .push(AnalyticInstance::chrome(instance));
        self.analytic_chrome_count += 1;
        self.push_paint_cmd(PaintCmd::Analytic {
            instances: idx..idx + 1,
        });
    }

    /// Record a fill-only SDF rect instance. Backs the fast path of rectangle
    /// and rounded-rectangle fills.
    fn fill_rect_instance(&mut self, rect: Rect, radius: f32, color: [f32; 4]) {
        self.push_chrome_instance(
            rect,
            Background::Solid(color),
            EdgeWidths::default(),
            color,
            CornerRadii::uniform(radius),
        );
    }

    /// Record an outline-only SDF rect instance. Backs rectangle outline helpers.
    fn stroke_rect_instance(&mut self, rect: Rect, radius: f32, thickness: f32, color: [f32; 4]) {
        self.paint_quad_border(
            rect,
            EdgeWidths::uniform(thickness),
            color,
            CornerRadii::uniform(radius),
        );
    }

    /// Record one SDF circle instance for a translation-only circle. Same
    /// ordering contract as [`DrawList::push_chrome_instance`] but into the
    /// circle instance buffer / `Circle` runs. `thickness <= 0` is a filled
    /// disc; `> 0` is a ring centered on `radius`. The caller must already have
    /// checked `is_translate_only()`.
    fn push_circle_instance(
        &mut self,
        center: (f32, f32),
        radius: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        self.flush_soup();

        let m = self.current_transform();
        let (clip, clip_enabled) = match self.current_clip() {
            Some(c) => ([c.x, c.y, c.width, c.height], 1.0),
            None => ([0.0; 4], 0.0),
        };
        let inst = CircleInstance {
            center: [center.0 + m.tx, center.1 + m.ty, radius, thickness],
            color: self.apply_tint(color),
            clip,
            params: [clip_enabled, 0.0, 0.0, 0.0],
        };
        let idx = self.circle_instances.len() as u32;
        self.circle_instances.push(inst);

        match self.paint_cmds.last_mut() {
            Some(PaintCmd::Circle { instances }) if instances.end == idx => {
                instances.end = idx + 1;
            }
            _ => self.paint_cmds.push(PaintCmd::Circle {
                instances: idx..idx + 1,
            }),
        }
    }

    /// Paint one non-inset shadow around `border_box`.
    pub fn box_shadow_outset(
        &mut self,
        border_box: Rect,
        border_radii: CornerRadii,
        shadow: BoxShadow,
    ) {
        if !shadow.inset {
            self.push_box_shadow(border_box, border_radii, shadow, false);
        }
    }

    /// Paint one inset shadow inside the explicitly supplied padding box.
    pub fn box_shadow_inset(
        &mut self,
        padding_box: Rect,
        padding_radii: CornerRadii,
        shadow: BoxShadow,
    ) {
        if shadow.inset {
            self.push_box_shadow(padding_box, padding_radii, shadow, true);
        }
    }

    /// Paint matching outset declarations in reverse CSS declaration order.
    pub fn box_shadows_outset(
        &mut self,
        border_box: Rect,
        border_radii: CornerRadii,
        declarations: &[BoxShadow],
    ) {
        for shadow in declarations.iter().rev() {
            self.box_shadow_outset(border_box, border_radii, *shadow);
        }
    }

    /// Paint matching inset declarations in reverse CSS declaration order.
    pub fn box_shadows_inset(
        &mut self,
        padding_box: Rect,
        padding_radii: CornerRadii,
        declarations: &[BoxShadow],
    ) {
        for shadow in declarations.iter().rev() {
            self.box_shadow_inset(padding_box, padding_radii, *shadow);
        }
    }

    fn push_box_shadow(
        &mut self,
        element: Rect,
        radii: CornerRadii,
        shadow: BoxShadow,
        inset: bool,
    ) {
        if element.is_empty() || shadow.color[3] <= 0.0 {
            return;
        }
        let transform = self.current_transform();
        let values = [
            element.x,
            element.y,
            element.width,
            element.height,
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
            shadow.offset[0],
            shadow.offset[1],
            shadow.blur,
            shadow.spread,
            shadow.color[0],
            shadow.color[1],
            shadow.color[2],
            shadow.color[3],
            transform.a,
            transform.b,
            transform.c,
            transform.d,
            transform.tx,
            transform.ty,
        ];
        if values.iter().any(|v| !v.is_finite()) {
            self.dropped_degenerate += 1;
            return;
        }

        let blur = shadow.blur.max(0.0);
        let sigma = blur * 0.5;
        let delta = if inset { -shadow.spread } else { shadow.spread };
        let mut width = element.width + 2.0 * delta;
        let mut height = element.height + 2.0 * delta;
        let mut x = element.x + shadow.offset[0] - delta;
        let mut y = element.y + shadow.offset[1] - delta;
        let collapsed = width <= 0.0 || height <= 0.0;
        if collapsed && !inset {
            self.dropped_degenerate += 1;
            return;
        }
        if collapsed {
            x += width * 0.5;
            y += height * 0.5;
            width = 0.0;
            height = 0.0;
        }

        let element_radii = normalize_shadow_radii(radii.as_array(), element.width, element.height);
        let adjusted = element_radii.map(|r| css_spread_radius(r, delta));
        let shadow_radii = normalize_shadow_radii(adjusted, width.max(0.0), height.max(0.0));
        let shadow_rect = Rect::new(x, y, width, height);

        // Translation is the dominant widget transform. Its inverse linear part
        // is exactly identity, so avoid determinant/division and five roots per
        // shadow while producing the same instance bytes and raster bounds.
        let (sigma_y, sigma_x_conditional, beta, coverage_pad, blur_pad) =
            if transform.is_translate_only() {
                (sigma, sigma, 0.0, [0.5, 0.5], [3.0 * sigma, 3.0 * sigma])
            } else {
                // CSS blurs after transforming the element, so its Gaussian is
                // isotropic in screen space. Pull sigma² I back through the
                // affine. For A^-1 = B, local covariance is sigma² B Bᵀ. The
                // shader uses its y marginal and x|y conditional.
                let Some(inverse) = transform.try_inverse() else {
                    self.dropped_degenerate += 1;
                    return;
                };
                let row_x_norm = inverse.a.hypot(inverse.b);
                let row_y_norm = inverse.c.hypot(inverse.d);
                let sigma_y = sigma * row_y_norm;
                let covariance_xy = sigma * sigma * (inverse.a * inverse.c + inverse.b * inverse.d);
                let beta = if sigma_y > 1.0e-5 {
                    covariance_xy / (sigma_y * sigma_y)
                } else {
                    0.0
                };
                let sigma_x_conditional = if sigma > 1.0e-5 {
                    let variance_x = sigma * sigma * row_x_norm * row_x_norm;
                    (variance_x - beta * covariance_xy).max(0.0).sqrt()
                } else {
                    0.0
                };
                (
                    sigma_y,
                    sigma_x_conditional,
                    beta,
                    [
                        0.5 * (inverse.a.abs() + inverse.b.abs()),
                        0.5 * (inverse.c.abs() + inverse.d.abs()),
                    ],
                    [3.0 * sigma * row_x_norm, 3.0 * sigma * row_y_norm],
                )
            };

        // A centered one-screen-pixel square pulled through the inverse has
        // local half-extents equal to half its row L1 norms. The blur support
        // adds the 3-sigma ellipse AABB (row L2 norms).
        let raster_base = if inset { element } else { shadow_rect };
        let raster_pad = if inset {
            coverage_pad
        } else {
            [coverage_pad[0] + blur_pad[0], coverage_pad[1] + blur_pad[1]]
        };
        let raster = Rect::new(
            raster_base.x - raster_pad[0],
            raster_base.y - raster_pad[1],
            raster_base.width + 2.0 * raster_pad[0],
            raster_base.height + 2.0 * raster_pad[1],
        );
        let current_clip = self.current_clip();
        if let Some(clip) = current_clip {
            let raster_world = if transform.is_translate_only() {
                Rect::new(
                    raster.x + transform.tx,
                    raster.y + transform.ty,
                    raster.width,
                    raster.height,
                )
            } else {
                transform.transform_rect_aabb(raster)
            };
            if clip.intersection(raster_world).is_none() {
                return;
            }
        }

        self.flush_soup();
        let (clip, clip_enabled) = current_clip
            .map(|c| ([c.x, c.y, c.width, c.height], 1.0))
            .unwrap_or(([0.0; 4], 0.0));
        let instance = ShadowInstance {
            linear: [transform.a, transform.b, transform.c, transform.d],
            translation: [transform.tx, transform.ty, clip_enabled, inset as u8 as f32],
            raster_rect: [raster.x, raster.y, raster.width, raster.height],
            shadow_rect: [
                shadow_rect.x,
                shadow_rect.y,
                shadow_rect.width,
                shadow_rect.height,
            ],
            element_rect: [element.x, element.y, element.width, element.height],
            color: self.apply_tint(shadow.color),
            shadow_radii,
            element_radii,
            clip,
            params: [sigma_y, collapsed as u8 as f32, sigma_x_conditional, beta],
        };
        let idx = self.analytic_instances.len() as u32;
        self.analytic_instances
            .push(AnalyticInstance::shadow(instance));
        self.analytic_shadow_count += 1;
        self.push_paint_cmd(PaintCmd::Analytic {
            instances: idx..idx + 1,
        });
    }

    /// Ordered commands consumed by the renderer and debug report.
    pub(crate) fn paint_commands(&self) -> &[PaintCmd] {
        &self.paint_cmds
    }

    /// Number of chrome records in the heterogeneous analytic stream.
    pub fn chrome_instance_count(&self) -> usize {
        self.analytic_chrome_count
    }

    /// Iterate chrome payloads without maintaining a duplicate production vector.
    pub fn chrome_instances(&self) -> impl Iterator<Item = ChromeInstance> + '_ {
        self.analytic_instances
            .iter()
            .filter_map(AnalyticInstance::as_chrome)
    }

    /// Return the `index`th chrome payload.
    pub fn chrome_instance(&self, index: usize) -> Option<ChromeInstance> {
        self.chrome_instances().nth(index)
    }

    /// Reserved record capacity shared by chrome and shadows.
    pub fn analytic_instance_capacity(&self) -> usize {
        self.analytic_instances.capacity()
    }

    /// The bytes this list's own buffers have reserved: every array's
    /// capacity times its element size. A text's content and range lists
    /// are shared reference-counted values and are not counted, so this is
    /// what keeping the list costs beyond what its texts already hold.
    pub fn heap_bytes(&self) -> usize {
        fn bytes<T>(v: &Vec<T>) -> usize {
            v.capacity() * std::mem::size_of::<T>()
        }
        let total = bytes(&self.vertices)
            + bytes(&self.indices)
            + bytes(&self.texts)
            + bytes(&self.icons)
            + bytes(&self.nine_slices)
            + bytes(&self.analytic_instances)
            + bytes(&self.stroke_points)
            + bytes(&self.circle_instances)
            + bytes(&self.paint_cmds)
            + bytes(&self.clip_stack)
            + bytes(&self.viewport_clips)
            + bytes(&self.transform_stack)
            + bytes(&self.tint_stack)
            + bytes(&self.debug_scopes)
            + bytes(&self.debug_scope_stack)
            + bytes(&self.selectable);
        #[cfg(feature = "phosphor-icons")]
        let total = total + bytes(&self.icons_msdf);
        total
    }

    /// Reserve shared chrome/shadow record capacity.
    pub fn reserve_analytic_instances(&mut self, additional: usize) {
        self.analytic_instances.reserve(additional);
    }

    /// Number of shadow records in the heterogeneous analytic stream.
    pub fn shadow_instance_count(&self) -> usize {
        self.analytic_shadow_count
    }

    /// Iterate shadow payloads without maintaining a duplicate production vector.
    pub fn shadow_instances(&self) -> impl Iterator<Item = ShadowInstance> + '_ {
        self.analytic_instances
            .iter()
            .filter_map(AnalyticInstance::as_shadow)
    }

    /// Return the `index`th shadow payload.
    pub fn shadow_instance(&self, index: usize) -> Option<ShadowInstance> {
        self.shadow_instances().nth(index)
    }

    /// Number of stripe records in the heterogeneous analytic stream.
    pub fn stripe_instance_count(&self) -> usize {
        self.analytic_stripe_count
    }

    /// Iterate stripe payloads in paint order.
    pub fn stripe_instances(&self) -> impl Iterator<Item = StripeInstance> + '_ {
        self.analytic_instances
            .iter()
            .filter_map(AnalyticInstance::as_stripes)
    }

    /// Number of stroke segment records in the heterogeneous analytic stream.
    pub fn segment_instance_count(&self) -> usize {
        self.analytic_segment_count
    }

    /// Iterate stroke segment payloads in paint order.
    pub fn segment_instances(&self) -> impl Iterator<Item = SegmentInstance> + '_ {
        self.analytic_instances
            .iter()
            .filter_map(AnalyticInstance::as_segment)
    }

    /// Number of stroked arc records in the heterogeneous analytic stream.
    pub fn arc_instance_count(&self) -> usize {
        self.analytic_arc_count
    }

    /// Iterate stroked arc payloads in paint order.
    pub fn arc_instances(&self) -> impl Iterator<Item = ArcInstance> + '_ {
        self.analytic_instances
            .iter()
            .filter_map(AnalyticInstance::as_arc)
    }

    /// Index range for soup not yet represented by an explicit command.
    ///
    /// The renderer submits this once after the command stream. Keeping the
    /// mapping here prevents non-rendering consumers from duplicating the
    /// implicit-tail rule.
    pub(crate) fn trailing_soup_range(&self) -> std::ops::Range<u32> {
        self.soup_committed_indices..self.indices.len() as u32
    }

    fn push_paint_cmd(&mut self, cmd: PaintCmd) {
        match (self.paint_cmds.last_mut(), &cmd) {
            (Some(PaintCmd::Soup { indices: a }), PaintCmd::Soup { indices: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            (Some(PaintCmd::Analytic { instances: a }), PaintCmd::Analytic { instances: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            (Some(PaintCmd::Circle { instances: a }), PaintCmd::Circle { instances: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            (Some(PaintCmd::NineSlice { draws: a }), PaintCmd::NineSlice { draws: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            (Some(PaintCmd::Icon { draws: a }), PaintCmd::Icon { draws: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            #[cfg(feature = "phosphor-icons")]
            (Some(PaintCmd::IconMsdf { draws: a }), PaintCmd::IconMsdf { draws: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            (Some(PaintCmd::Text { draws: a }), PaintCmd::Text { draws: b })
                if a.end == b.start =>
            {
                a.end = b.end
            }
            _ => self.paint_cmds.push(cmd),
        }
    }

    /// Commit soup geometry appended since the last command into a `Soup`
    /// command, so a following command draws after it. No-op if nothing
    /// new was appended.
    fn flush_soup(&mut self) {
        let total = self.indices.len() as u32;
        if total > self.soup_committed_indices {
            self.push_paint_cmd(PaintCmd::Soup {
                indices: self.soup_committed_indices..total,
            });
            self.soup_committed_indices = total;
        }
    }

    /// Number of segments to approximate a circle of the given radius — enough
    /// for the curve to read as smooth without exploding vertex counts.
    fn circle_segments(radius: f32) -> usize {
        ((radius * 0.5).ceil() as usize).clamp(16, 64)
    }

    /// Add a filled circle, centered at `center`. Mirrors Teardown's
    /// `UiCircle(radius)`. Built as a triangle fan so it transforms like the
    /// other primitives.
    pub fn circle(&mut self, center: (f32, f32), radius: f32, color: [f32; 4]) {
        if radius <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        // Fast path: one SDF disc instance (smooth at any radius) instead of a
        // 16-64-segment fan. Falls back to the fan under rotation/scale.
        if self.current_transform().is_translate_only() {
            self.push_circle_instance(center, radius, 0.0, color);
            return;
        }
        let segs = Self::circle_segments(radius);
        for i in 0..segs {
            let a0 = std::f32::consts::TAU * i as f32 / segs as f32;
            let a1 = std::f32::consts::TAU * (i + 1) as f32 / segs as f32;
            let p0 = (center.0 + a0.cos() * radius, center.1 + a0.sin() * radius);
            let p1 = (center.0 + a1.cos() * radius, center.1 + a1.sin() * radius);
            self.triangle(center, p0, p1, color);
        }
    }

    /// Add a circle outline of the given `thickness`, centered on the path at
    /// `radius` (the band spans `radius ± thickness/2`). Mirrors Teardown's
    /// `UiCircleOutline(radius, thickness)`.
    pub fn circle_outline(
        &mut self,
        center: (f32, f32),
        radius: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        if radius <= 0.0 || thickness <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        // One SDF ring instance; under rotation or scale, a closed analytic
        // arc, which carries the full transform.
        if self.current_transform().is_translate_only() {
            self.push_circle_instance(center, radius, thickness, color);
            return;
        }
        self.stroke_arc(
            [center.0, center.1],
            radius,
            0.0,
            std::f32::consts::TAU,
            &Stroke::new(thickness),
            color,
        );
    }

    /// Paint `highlight` behind the selected part of each
    /// [`selectable`](TextBlock::selectable) block drawn from now on; `None`
    /// paints none. Usually set for every layer at once through
    /// [`LayerStack::set_text_highlight`](crate::LayerStack::set_text_highlight).
    pub fn set_text_highlight(&mut self, highlight: Option<crate::TextHighlight>) {
        self.text_highlight = highlight;
    }

    /// The [`selectable`](TextBlock::selectable) blocks drawn so far, with
    /// their keys, as drawn: in screen space.
    pub fn selectable_texts(&self) -> impl Iterator<Item = (crate::TextKey, &TextBlock)> {
        self.selectable
            .iter()
            .map(|&(key, index)| (key, &self.texts[index as usize]))
    }

    /// The selected part of `block`, painted behind it, in the block's own
    /// (pre-transform) space.
    fn paint_text_highlight(&mut self, block: &TextBlock) {
        let (Some(highlight), Some(key)) = (self.text_highlight, block.selectable) else {
            return;
        };
        if block.vertical {
            return;
        }
        let Some(range) = highlight.range_of(key, block.content.len()) else {
            return;
        };
        let rects = {
            let handle = self.text_measurer.font_system_handle();
            let mut shared = handle.lock().expect("FontSystem poisoned");
            let (layout, _) = shared.resolve(
                &crate::shaping::LayoutSpec::of_block(block),
                &block.content,
                block.prepared.as_ref(),
            );
            crate::text_select::highlight_rects(layout, range)
        };
        // The block's own clip is in screen space; bring it back through the
        // transform the quads go through.
        let own_clip = block
            .clip
            .map(|clip| self.current_transform().inverse().transform_rect_aabb(clip));
        if let Some(clip) = own_clip {
            self.push_clip(clip);
        }
        for rect in rects {
            self.quad(
                block.x + rect.x,
                block.y + rect.y,
                rect.width,
                rect.height,
                highlight.color,
            );
        }
        if own_clip.is_some() {
            self.pop_clip();
        }
    }

    /// Add text. The block's origin is transformed through the current
    /// affine; uniform scale (the geometric mean of the X and Y axis basis
    /// lengths, i.e. `sqrt(|det|)`) is applied to font_size, line_height and
    /// max_width. Under non-uniform scale this picks the "average" zoom so a
    /// 2x-by-1x stretch becomes ~1.41x text rather than picking only one axis.
    /// Rotation/shear is **not supported** by the text pipeline (glyphs are
    /// emitted as axis-aligned MSDF quads) — when the transform has any
    /// rotation we log a one-shot warning and render axis-aligned.
    pub fn text(&mut self, mut block: TextBlock) {
        let m = self.current_transform();
        if !m.is_axis_aligned() && !self.text_rotation_warned {
            log::warn!(
                "wgpu-gameui: TextBlock pushed under a rotated/sheared transform — \
                 text will render axis-aligned (MSDF text pipeline limitation)"
            );
            self.text_rotation_warned = true;
        }

        // When span mode is active, the display content is the concatenated
        // span texts, so the shape cache and the caret calls all operate on
        // the same string.
        if let Some(content) = span_content(&block) {
            block.content = content.into();
        }

        // Apply tint to the block colour and to per-span colour/underline
        // overrides. Tint is colour-only, so we do it before the position
        // transform (order w.r.t. position doesn't matter here, but doing it
        // early lets the underline quads below use the already-tinted colour).
        let tint = self.current_tint();
        if tint != [1.0, 1.0, 1.0, 1.0] {
            // cosmic_text::Color is RGBA8; multiply per-channel via the public accessors.
            let c = block.color;
            let [r, g, b, a] = crate::color::to_rgba8([
                c.r() as f32 / 255.0 * tint[0],
                c.g() as f32 / 255.0 * tint[1],
                c.b() as f32 / 255.0 * tint[2],
                c.a() as f32 / 255.0 * tint[3],
            ]);
            block.color = cosmic_text::Color::rgba(r, g, b, a);
            // Tint per-span/range colour and underline overrides with the same factor.
            for span in &mut block.spans {
                if let Some(c) = &mut span.color {
                    c[0] = (c[0] * tint[0]).clamp(0.0, 1.0);
                    c[1] = (c[1] * tint[1]).clamp(0.0, 1.0);
                    c[2] = (c[2] * tint[2]).clamp(0.0, 1.0);
                    c[3] = (c[3] * tint[3]).clamp(0.0, 1.0);
                }
                // Only an explicit underline colour needs tinting here; an
                // inheriting underline reads the already-tinted span/block colour
                // at emission time.
                if let Underline::Color(c) = &mut span.underline {
                    c[0] = (c[0] * tint[0]).clamp(0.0, 1.0);
                    c[1] = (c[1] * tint[1]).clamp(0.0, 1.0);
                    c[2] = (c[2] * tint[2]).clamp(0.0, 1.0);
                    c[3] = (c[3] * tint[3]).clamp(0.0, 1.0);
                }
            }
            // Range styles are shared by retained editors; preserve that Arc and
            // defer tint multiplication to glyph placement instead of cloning it.
            block.style_range_tint = tint;
        }

        // Emit underline rects for the spans and style ranges that ask for
        // one, BEFORE transforming block.x/block.y. We use the original
        // (pre-transform, pre-scale) font_size and position, so that
        // `self.quad()` can apply the active transform uniformly — matching
        // exactly what the text pipeline does. Soup geometry draws before text
        // glyphs, so the underlines naturally appear beneath the MSDF rendering.
        let underlined = block
            .spans
            .iter()
            .any(|s| !matches!(s.underline, Underline::None))
            || block
                .style_ranges
                .iter()
                .any(|r| !matches!(r.underline, Underline::None));
        if underlined {
            // The block colour (already tinted above), as the fallback for an
            // inheriting underline on a span or range with no colour of its own.
            let block_rgba = [
                block.color.r() as f32 / 255.0,
                block.color.g() as f32 / 255.0,
                block.color.b() as f32 / 255.0,
                block.color.a() as f32 / 255.0,
            ];
            // Inherit → the run's text colour (or the block colour); Color →
            // the explicit override; None → no underline.
            let color_of = |underline: Underline, own: Option<[f32; 4]>| match underline {
                Underline::None => None,
                Underline::Inherit => Some(own.unwrap_or(block_rgba)),
                Underline::Color(c) => Some(c),
            };
            let mut runs: Vec<(std::ops::Range<usize>, [f32; 4])> = Vec::new();
            let mut span_byte = 0usize;
            for span in &block.spans {
                let end = span_byte + span.text.len();
                if let Some(c) = color_of(span.underline, span.color) {
                    runs.push((span_byte..end, c));
                }
                span_byte = end;
            }
            // Range colours are tinted where their glyphs are placed; tint
            // their underlines the same way here.
            let tint = block.style_range_tint;
            let tinted = |c: [f32; 4]| std::array::from_fn(|i| (c[i] * tint[i]).clamp(0.0, 1.0));
            for range in block.style_ranges.iter() {
                let own = range.color.map(tinted);
                let underline = match range.underline {
                    Underline::Color(c) => Underline::Color(tinted(c)),
                    other => other,
                };
                if let Some(c) = color_of(underline, own) {
                    runs.push((range.range.clone(), c));
                }
            }

            let mut thickness = (block.font_size * 0.07).max(1.0);
            let m = self.current_transform();
            let snap = m.is_translate_only();
            if snap {
                thickness = thickness.round();
            }
            for segment in self.underline_segments(&block, &mut runs) {
                let mut y = block.y + segment.y;
                if snap {
                    // On whole pixels, like a browser's underline: a
                    // fractional one splits across two rows, neither solid.
                    // `floor(x + 0.5)`, not `round`, so a list moved by
                    // whole pixels draws its underlines where recording it
                    // there would: `round` breaks a tie away from zero, which
                    // goes up on one side of the origin and down on the other.
                    y = (y + m.ty + 0.5).floor() - m.ty;
                }
                self.quad(
                    block.x + segment.x,
                    y,
                    segment.width,
                    thickness,
                    segment.color,
                );
            }
        }

        self.paint_text_highlight(&block);

        // Transform origin.
        let origin = m.transform_point([block.x, block.y]);
        block.x = origin[0];
        block.y = origin[1];

        // Apply uniform-ish scale: geometric mean of the two basis lengths,
        // which equals sqrt(|det|). This handles non-uniform axis-aligned
        // scale gracefully (picks the average zoom instead of dropping a
        // dimension).
        let scale = self.text_scale();
        if scale != 1.0 {
            block.font_size *= scale;
            block.line_height *= scale;
            block.max_width *= scale;
            block.letter_spacing *= scale;
        }
        // Grid-fitted hinting assumes an axis-aligned uniform scale; under
        // non-uniform scale (e.g. vertical squash/stretch menu animations) or
        // rotation, reuse existing scalable/cached MSDF tiles instead of
        // generating throwaway per-pixel-size hinted entries.
        if !m.is_axis_aligned() || (m.a.abs() - m.d.abs()).abs() > 1e-4 {
            block.hinting = false;
        }

        // Only the clips cut the text: the active clip, narrowed by the block's
        // own clip if it has one. Not the block's layout box: text can reach
        // past `max_width` (`WrapMode::None`, a word too long for `Word`) or
        // start outside the clip (a scrolled field or view), and that part is
        // visible wherever the clip allows.
        if let Some(clip) = self.current_clip() {
            block.clip = Some(match block.clip {
                Some(own) => own
                    .intersection(clip)
                    .unwrap_or(Rect::new(clip.x, clip.y, 0.0, 0.0)),
                None => clip,
            });
        }
        self.flush_soup();
        let start = self.texts.len() as u32;
        if let Some(key) = block.selectable.filter(|_| !block.vertical) {
            self.selectable.push((key, start));
        }
        self.texts.push(block);
        self.push_paint_cmd(PaintCmd::Text {
            draws: start..start + 1,
        });
    }

    /// Add a vector icon from any registered icon font, fit-centered into `rect`
    /// and rendered crisp at any size through the MSDF icon atlas. `tint`
    /// multiplies the fill (use `[1.0; 4]` for the icon's natural color). Honors
    /// the current transform, tint stack, and clip. No-op for a zero-area rect.
    ///
    /// Resolve the [`IconGlyph`] once at startup (see
    /// [`icon_glyph`](crate::render::icon_glyph)) and keep it — it is `Copy`.
    #[cfg(feature = "phosphor-icons")]
    pub fn icon_msdf(&mut self, rect: Rect, glyph: IconGlyph, tint: [f32; 4]) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            self.dropped_degenerate += 1;
            return;
        }
        self.flush_soup();
        let start = self.icons_msdf.len() as u32;
        self.icons_msdf.push(IconMsdf {
            local: rect,
            transform: self.current_transform(),
            glyph,
            tint: self.apply_tint(tint),
            clip: self.current_clip(),
        });
        self.push_paint_cmd(PaintCmd::IconMsdf {
            draws: start..start + 1,
        });
    }

    /// [`icon_msdf`](Self::icon_msdf) for the built-in Phosphor set — resolves
    /// the enum to its glyph at push time. No-op if the glyph is unresolvable
    /// (which the library's tests rule out for the curated set).
    #[cfg(feature = "phosphor-icons")]
    pub fn phosphor_icon(&mut self, rect: Rect, icon: PhosphorIcon, tint: [f32; 4]) {
        if let Some(glyph) = icon.glyph() {
            self.icon_msdf(rect, glyph, tint);
        }
    }

    /// Add a textured icon by name. The renderer will resolve `icon_key` against
    /// its `SpriteAtlas` at render time.
    pub fn icon(&mut self, icon_key: &str, x: f32, y: f32, width: f32, height: f32) {
        let corners = self
            .current_transform()
            .transform_rect_corners(Rect::new(x, y, width, height));
        self.flush_soup();
        let start = self.icons.len() as u32;
        self.icons.push(IconDraw {
            corners,
            sprite: None,
            icon_key: icon_key.to_string(),
            tint: self.current_tint(),
            clip: self.current_clip(),
            src: None,
            wrap: false,
        });
        self.push_paint_cmd(PaintCmd::Icon {
            draws: start..start + 1,
        });
    }

    /// Add a textured icon by pre-resolved sprite handle, with optional tint.
    /// Cheaper than [`DrawList::icon`] — no per-frame name lookup.
    pub fn icon_sprite(
        &mut self,
        sprite: SpriteId,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        tint: [f32; 4],
    ) {
        let corners = self
            .current_transform()
            .transform_rect_corners(Rect::new(x, y, width, height));
        self.flush_soup();
        let start = self.icons.len() as u32;
        self.icons.push(IconDraw {
            corners,
            sprite: Some(sprite),
            icon_key: String::new(),
            tint: self.apply_tint(tint),
            clip: self.current_clip(),
            src: None,
            wrap: false,
        });
        self.push_paint_cmd(PaintCmd::Icon {
            draws: start..start + 1,
        });
    }

    /// Draw a loaded image sprite filling `dest`, tinted by `tint`. Equivalent
    /// to [`DrawList::icon_sprite`] with a `Rect` destination. Backs Teardown's
    /// `UiImage(path)` / `UiFillImage`.
    pub fn image(&mut self, sprite: SpriteId, dest: Rect, tint: [f32; 4]) {
        self.push_image(sprite, dest, None, tint);
    }

    /// Draw a cropped region of a loaded image sprite into `dest`. `src_uv` is a
    /// normalized `[u0, v0, u1, v1]` sub-rect (0..1) within the sprite. Backs
    /// Teardown's `UiImage(path, x0, y0, x1, y1)`.
    pub fn image_cropped(
        &mut self,
        sprite: SpriteId,
        dest: Rect,
        src_uv: [f32; 4],
        tint: [f32; 4],
    ) {
        self.push_image(sprite, dest, Some(src_uv), tint);
    }

    /// Draw a loaded image sprite **tiled** across `dest` at its natural size:
    /// the source repeats edge-to-edge (u1/v1 of `src_uv` are the tile count
    /// along each axis, may exceed 1) and a partial tile at the right/bottom
    /// edge is cropped to the draw. Repetition happens in the fragment shader
    /// (region-relative `fract`), so one instance covers any destination — a
    /// fullscreen backdrop costs one instance, not one per tile.
    pub fn image_tiled(
        &mut self,
        sprite: SpriteId,
        dest: Rect,
        tile_span_uv: [f32; 4],
        tint: [f32; 4],
    ) {
        let corners = self.current_transform().transform_rect_corners(dest);
        self.flush_soup();
        let start = self.icons.len() as u32;
        self.icons.push(IconDraw {
            corners,
            sprite: Some(sprite),
            icon_key: String::new(),
            tint: self.apply_tint(tint),
            clip: self.current_clip(),
            src: Some(tile_span_uv),
            wrap: true,
        });
        self.push_paint_cmd(PaintCmd::Icon {
            draws: start..start + 1,
        });
    }

    fn push_image(&mut self, sprite: SpriteId, dest: Rect, src: Option<[f32; 4]>, tint: [f32; 4]) {
        let corners = self.current_transform().transform_rect_corners(dest);
        self.flush_soup();
        let start = self.icons.len() as u32;
        self.icons.push(IconDraw {
            corners,
            sprite: Some(sprite),
            icon_key: String::new(),
            tint: self.apply_tint(tint),
            clip: self.current_clip(),
            src,
            wrap: false,
        });
        self.push_paint_cmd(PaintCmd::Icon {
            draws: start..start + 1,
        });
    }

    /// Add a nine-slice textured panel by name.
    pub fn nine_slice(&mut self, x: f32, y: f32, width: f32, height: f32, texture_key: &str) {
        self.flush_soup();
        let start = self.nine_slices.len() as u32;
        self.nine_slices.push(NineSliceDraw {
            local: Rect::new(x, y, width, height),
            transform: self.current_transform(),
            nine_slice: None,
            texture_key: texture_key.to_string(),
            tint: self.current_tint(),
            clip: self.current_clip(),
        });
        self.push_paint_cmd(PaintCmd::NineSlice {
            draws: start..start + 1,
        });
    }

    /// Add a nine-slice panel by pre-resolved handle.
    pub fn nine_slice_id(
        &mut self,
        id: NineSliceId,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        tint: [f32; 4],
    ) {
        self.flush_soup();
        let start = self.nine_slices.len() as u32;
        self.nine_slices.push(NineSliceDraw {
            local: Rect::new(x, y, width, height),
            transform: self.current_transform(),
            nine_slice: Some(id),
            texture_key: String::new(),
            tint: self.apply_tint(tint),
            clip: self.current_clip(),
        });
        self.push_paint_cmd(PaintCmd::NineSlice {
            draws: start..start + 1,
        });
    }
}

/// Where a clip that shows nothing is stored: one place, however it was
/// reached, so that clips reached by nesting and by placing agree.
const NO_CLIP_AREA: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 0.0,
    height: 0.0,
};

/// `rect` as it is, if it has area.
fn shows_something(rect: Rect) -> Option<Rect> {
    (rect.width > 0.0 && rect.height > 0.0).then_some(rect)
}

/// Where [`DrawList::append_translated`] puts a list's records: moved by
/// `(dx, dy)` and cut by `clip`, both in world space.
#[derive(Clone, Copy)]
struct Placement {
    dx: f32,
    dy: f32,
    clip: Option<Rect>,
}

impl Placement {
    /// A record's clip, `stored`, as recording it under the placement would
    /// have left it: moved, then narrowed by the placement's clip the way
    /// [`DrawList::push_clip`] narrows a nested one. A clip that shows
    /// nothing stays at the origin, where recording stores one.
    fn clip(&self, stored: Option<Rect>) -> Option<Rect> {
        let Some(own) = stored else {
            return self.clip;
        };
        let own = Rect::new(own.x + self.dx, own.y + self.dy, own.width, own.height);
        let clip = match self.clip {
            Some(outer) => outer.intersection(own),
            None => shows_something(own),
        };
        Some(clip.unwrap_or(NO_CLIP_AREA))
    }

    /// [`clip`](Self::clip) for a clip stored as a rect and an enable flag.
    fn packed_clip(&self, rect: [f32; 4], enabled: f32) -> ([f32; 4], f32) {
        let stored = (enabled > 0.5).then(|| Rect::new(rect[0], rect[1], rect[2], rect[3]));
        match self.clip(stored) {
            Some(c) => ([c.x, c.y, c.width, c.height], 1.0),
            None => ([0.0; 4], 0.0),
        }
    }

    fn vertex(&self, mut vertex: Vertex) -> Vertex {
        vertex.position[0] += self.dx;
        vertex.position[1] += self.dy;
        (vertex.clip, vertex.clip_enabled) = self.packed_clip(vertex.clip, vertex.clip_enabled);
        vertex
    }

    /// The analytic record moved, or `None` for a shadow recording would
    /// have culled: one whose blur box misses its clip.
    fn analytic(&self, record: &AnalyticInstance) -> Option<AnalyticInstance> {
        let mut record = *record;
        let kind = record.kind;
        let p = &mut record.payload;
        // Translate-only records carry an identity linear part and their
        // position folded into their coordinates; the rest, a transform.
        let translate_only = p[0] == [1.0, 0.0, 0.0, 1.0];
        let (clip, enabled) = self.packed_clip(p[8], p[1][2]);
        p[8] = clip;
        p[1][2] = enabled;
        let move_translation = |p: &mut [[f32; 4]; 10]| {
            p[1][0] += self.dx;
            p[1][1] += self.dy;
        };
        match kind {
            ANALYTIC_KIND_CHROME | ANALYTIC_KIND_STRIPES => {
                if translate_only {
                    p[2][0] += self.dx;
                    p[2][1] += self.dy;
                } else {
                    move_translation(p);
                }
                if kind == ANALYTIC_KIND_CHROME {
                    p[9][2] = enabled;
                }
            }
            ANALYTIC_KIND_SHADOW => {
                // Shadow rects stay local even when translate-only.
                move_translation(p);
                if enabled > 0.5 {
                    let raster = Rect::new(p[2][0], p[2][1], p[2][2], p[2][3]);
                    let [a, b, c, d] = p[0];
                    let raster_world = if translate_only {
                        Rect::new(
                            raster.x + p[1][0],
                            raster.y + p[1][1],
                            raster.width,
                            raster.height,
                        )
                    } else {
                        Affine2::new(a, b, p[1][0], c, d, p[1][1]).transform_rect_aabb(raster)
                    };
                    let clip = Rect::new(clip[0], clip[1], clip[2], clip[3]);
                    clip.intersection(raster_world)?;
                }
            }
            ANALYTIC_KIND_SEGMENT => {
                if translate_only {
                    for end in [0, 2] {
                        p[2][end] += self.dx;
                        p[2][end + 1] += self.dy;
                    }
                    // A neighbour is a point only where its end is a join;
                    // elsewhere it is a zero placeholder.
                    for (side, at) in [(0, 0), (1, 2)] {
                        if p[5][side] >= stroke::STYLE_ROUND_JOIN {
                            p[4][at] += self.dx;
                            p[4][at + 1] += self.dy;
                        }
                    }
                } else {
                    move_translation(p);
                }
            }
            ANALYTIC_KIND_ARC => {
                // Translate-only arcs carry their centre and box in world space.
                if translate_only {
                    for slot in [2, 9] {
                        p[slot][0] += self.dx;
                        p[slot][1] += self.dy;
                    }
                } else {
                    move_translation(p);
                }
            }
            kind => unreachable!("unknown analytic kind {kind}"),
        }
        Some(record)
    }

    fn circle(&self, mut circle: CircleInstance) -> CircleInstance {
        circle.center[0] += self.dx;
        circle.center[1] += self.dy;
        (circle.clip, circle.params[0]) = self.packed_clip(circle.clip, circle.params[0]);
        circle
    }

    fn icon(&self, icon: &IconDraw) -> IconDraw {
        let mut icon = icon.clone();
        for corner in &mut icon.corners {
            corner[0] += self.dx;
            corner[1] += self.dy;
        }
        icon.clip = self.clip(icon.clip);
        icon
    }

    fn nine_slice(&self, draw: &NineSliceDraw) -> NineSliceDraw {
        let mut draw = draw.clone();
        draw.transform.tx += self.dx;
        draw.transform.ty += self.dy;
        draw.clip = self.clip(draw.clip);
        draw
    }

    #[cfg(feature = "phosphor-icons")]
    fn icon_msdf(&self, mut icon: IconMsdf) -> IconMsdf {
        icon.transform.tx += self.dx;
        icon.transform.ty += self.dy;
        icon.clip = self.clip(icon.clip);
        icon
    }

    fn text(&self, text: &TextBlock) -> TextBlock {
        let mut text = text.clone();
        text.x += self.dx;
        text.y += self.dy;
        text.clip = self.clip(text.clip);
        text
    }
}

/// One underline of a text block, relative to the block's origin.
struct UnderlineSegment {
    x: f32,
    /// The underline's top.
    y: f32,
    width: f32,
    color: [f32; 4],
}

/// Component-wise linear interpolation between two RGBA colors at `t ∈ [0,1]`.
fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

fn css_spread_radius(radius: f32, spread: f32) -> f32 {
    let radius = radius.max(0.0);
    if spread > 0.0 && radius < spread {
        let ratio = radius / spread - 1.0;
        (radius + spread * (1.0 + ratio * ratio * ratio)).max(0.0)
    } else {
        (radius + spread).max(0.0)
    }
}

fn normalize_shadow_radii(mut radii: [f32; 4], width: f32, height: f32) -> [f32; 4] {
    for radius in &mut radii {
        *radius = radius.max(0.0);
    }
    let mut factor: f32 = 1.0;
    for (extent, sum) in [
        (width, radii[0] + radii[1]),
        (width, radii[3] + radii[2]),
        (height, radii[0] + radii[3]),
        (height, radii[1] + radii[2]),
    ] {
        if sum > 0.0 {
            factor = factor.min((extent.max(0.0) / sum).min(1.0));
        }
    }
    radii.map(|radius| radius * factor)
}

/// The content a block in span mode is drawn with: its spans' texts, joined.
/// `None` for a block that isn't in span mode, whose content is its own.
fn span_content(block: &TextBlock) -> Option<String> {
    (!block.spans.is_empty()).then(|| block.spans.iter().map(|s| s.text.as_str()).collect())
}

/// The spec `block` is laid out with when drawn at `scale`, as
/// [`DrawList::text`] scales it.
fn scaled_spec(block: &TextBlock, scale: f32) -> crate::shaping::LayoutSpec<'_> {
    let mut spec = crate::shaping::LayoutSpec::of_block(block);
    spec.font_size *= scale;
    spec.line_height *= scale;
    spec.max_width = spec.max_width.map(|width| width * scale);
    spec.letter_spacing *= scale;
    spec
}

#[path = "draw_list_patch.rs"]
mod patch;
pub use patch::{Placed, PlacedLog, RecordCounts, RecordSpan};

#[path = "draw_list_edits.rs"]
mod edits;
pub(crate) use edits::{EditLog, ListVersion};

#[cfg(test)]
#[path = "draw_list_caret_tests.rs"]
mod caret_tests;

#[cfg(test)]
mod tests;
