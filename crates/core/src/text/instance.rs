//! One MSDF quad as the GPU takes it.

use super::*;

/// One MSDF quad, a glyph or an icon — matches `vs_msdf` in `ui_msdf.wgsl`.
/// Drawn as an instance of the shared unit quad, like the other instanced
/// pipelines: the vertex shader places the quad's corner and its atlas texel,
/// so a glyph uploads one record rather than six vertices repeating the same
/// colour, clip and effect. Packed to 64 bytes: only positions and the clip
/// need full floats.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct MsdfInstance {
    /// The quad's top-left corner in world space.
    origin: [f32; 2],
    /// From the top-left corner to the top-right one, and to the bottom-left
    /// one: a parallelogram, so an icon's transform can rotate or shear it.
    axis_x: [f32; 2],
    axis_y: [f32; 2],
    /// Clip rect `[x, y, w, h]` (ignored unless the clip flag in `params` is
    /// set).
    pub(crate) clip: [f32; 4],
    /// The tile's atlas rect in texels, `[x0, y0, x1, y1]`. Texels rather than
    /// a fraction of the atlas, so the quad doesn't depend on the atlas's size:
    /// growing it never moves a tile.
    pub(super) texels: [u16; 4],
    /// Fill colour, sRGB-encoded, 8 bits a channel.
    pub(super) fill: [u8; 4],
    /// Outline/glow color composited under the fill (a == 0 disables).
    outline: [u8; 4],
    /// `[clip_enabled, px_range, outline_width, softness]` as f16 bits:
    /// whether `clip` applies; the field's distance-ramp width in atlas
    /// texels (constant per atlas); the outline width in screen px (the glyph
    /// grown outward by this much); extra AA spread in screen px (soft
    /// shadows / glow, 0 is crisp).
    params: [u16; 4],
}

impl MsdfInstance {
    /// A quad over `corners` (top-left, top-right, bottom-left; the fourth
    /// completes the parallelogram) showing `tile`. Only icons draw one quad
    /// at a time.
    #[cfg(feature = "phosphor-icons")]
    pub(super) fn new(
        corners: [[f32; 2]; 3],
        tile: &AtlasRegion,
        fill: [f32; 4],
        outline: [f32; 4],
        clip: Option<[f32; 4]>,
        shape: [f32; 3],
    ) -> Self {
        Self::new_memo(
            corners,
            tile,
            fill,
            outline,
            clip,
            shape,
            &mut QuadMemo::default(),
        )
    }

    /// A quad over `[tl, tr, bl]` (the fourth corner completes the
    /// parallelogram) showing `tile`, converting the colours and parameters
    /// through `memo`, which a run of quads that share them (a block's
    /// glyphs) reuses.
    pub(super) fn new_memo(
        [tl, tr, bl]: [[f32; 2]; 3],
        tile: &AtlasRegion,
        fill: [f32; 4],
        outline: [f32; 4],
        clip: Option<[f32; 4]>,
        [px_range, outline_width, softness]: [f32; 3],
        memo: &mut QuadMemo,
    ) -> Self {
        let texel = |v: u32| u16::try_from(v).expect("MSDF atlas is at most 4096 px");
        let clip_on = if clip.is_some() { 1.0 } else { 0.0 };
        Self {
            origin: tl,
            axis_x: [tr[0] - tl[0], tr[1] - tl[1]],
            axis_y: [bl[0] - tl[0], bl[1] - tl[1]],
            clip: clip.unwrap_or_default(),
            texels: [
                texel(tile.x),
                texel(tile.y),
                texel(tile.x + tile.w),
                texel(tile.y + tile.h),
            ],
            fill: memo.fill.convert(fill),
            outline: memo.outline.convert(outline),
            params: memo.params(clip_on, px_range, outline_width, softness),
        }
    }

    /// A quad over `corners` (as in [`new`](Self::new)) with an optional
    /// clip and nothing else set, for tests of what is drawn where.
    #[cfg(test)]
    pub(crate) fn placed(corners: [[f32; 2]; 3], clip: Option<[f32; 4]>) -> Self {
        let [tl, tr, bl] = corners;
        Self {
            origin: tl,
            axis_x: [tr[0] - tl[0], tr[1] - tl[1]],
            axis_y: [bl[0] - tl[0], bl[1] - tl[1]],
            clip: clip.unwrap_or_default(),
            texels: [0; 4],
            fill: [255; 4],
            outline: [0; 4],
            params: [if clip.is_some() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
                .map(|v| half::f16::from_f32(v).to_bits()),
        }
    }

    /// The quad's world-space corners: top-left, top-right, bottom-right,
    /// bottom-left.
    pub(crate) fn corners(&self) -> [[f32; 2]; 4] {
        let [ox, oy] = self.origin;
        let ([xx, xy], [yx, yy]) = (self.axis_x, self.axis_y);
        [
            [ox, oy],
            [ox + xx, oy + xy],
            [ox + xx + yx, oy + xy + yy],
            [ox + yx, oy + yy],
        ]
    }

    /// The origin and the two extents when the quad's sides lie along the
    /// axes (no rotation or shear), as a glyph's do: `corners` is then
    /// `origin`, `origin + (w, 0)`, `origin + (w, h)` and `origin + (0, h)`,
    /// to the last bit.
    pub(crate) fn upright(&self) -> Option<([f32; 2], f32, f32)> {
        (self.axis_x[1] == 0.0 && self.axis_y[0] == 0.0).then_some((
            self.origin,
            self.axis_x[0],
            self.axis_y[1],
        ))
    }

    /// The bits [`clip_enabled`](Self::clip_enabled) is read from: equal bits,
    /// equal answer.
    pub(crate) fn clip_flag_bits(&self) -> u16 {
        self.params[0]
    }

    /// Whether [`clip`](Self::clip) applies.
    pub(crate) fn clip_enabled(&self) -> bool {
        half::f16::from_bits(self.params[0]).to_f32() > 0.5
    }
}

/// The last colour and parameter conversions an [`MsdfInstance`] needed, kept
/// so the next quad with the same inputs (every glyph of a block shares its
/// colours and, nearly always, its parameters) doesn't convert them again:
/// rounding eight channels and narrowing four floats to half precision cost
/// more than the rest of building the quad. Keyed on the exact bits, so a hit
/// returns what the conversion would.
#[derive(Default)]
pub(crate) struct QuadMemo {
    fill: ColorMemo,
    outline: ColorMemo,
    params: Option<([u32; 4], [u16; 4])>,
}

#[derive(Default)]
struct ColorMemo(Option<([u32; 4], [u8; 4])>);

impl ColorMemo {
    fn convert(&mut self, color: [f32; 4]) -> [u8; 4] {
        let key = color.map(f32::to_bits);
        match self.0 {
            Some((k, v)) if k == key => v,
            _ => {
                let v = srgb8(color);
                self.0 = Some((key, v));
                v
            }
        }
    }
}

impl QuadMemo {
    fn params(
        &mut self,
        clip_on: f32,
        px_range: f32,
        outline_width: f32,
        softness: f32,
    ) -> [u16; 4] {
        let values = [clip_on, px_range, outline_width, softness];
        let key = values.map(f32::to_bits);
        match self.params {
            Some((k, v)) if k == key => v,
            _ => {
                let v = values.map(|v| half::f16::from_f32(v).to_bits());
                self.params = Some((key, v));
                v
            }
        }
    }
}

/// `color` (sRGB-encoded, 0 to 1 a channel) at 8 bits a channel, as an
/// [`MsdfInstance`] carries it.
pub(super) fn srgb8(color: [f32; 4]) -> [u8; 4] {
    color.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Per-instance MSDF attributes — matches [`MsdfInstance`] / `vs_msdf`
/// (location 0 is the base-mesh corner).
pub(super) const MSDF_INSTANCE_ATTRIBS: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    1 => Float32x2, // origin
    2 => Float32x2, // axis_x
    3 => Float32x2, // axis_y
    4 => Float32x4, // clip
    5 => Uint16x4,  // texels
    6 => Unorm8x4,  // fill
    7 => Unorm8x4,  // outline
    8 => Float16x4, // params
];
