//! An MSDF atlas on the GPU.

use super::*;

/// The bind-group layout (group 1) for an MSDF atlas: a filterable 2D texture +
/// a filtering sampler. Identical for the text glyph atlas and the icon atlas,
/// so one layout is shared across both `MsdfTextureGpu` instances and the
/// pipeline.
pub(super) fn create_msdf_atlas_bgl(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("msdf atlas bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// GPU mirror of an [`MsdfGlyphAtlas`]: the `Rgba8Unorm` (linear) atlas texture,
/// its filtering sampler, and the group-1 bind group consumed by the shared MSDF
/// pipeline. Extracting this keeps the (fragile) grow/upload/resize dance in one
/// place — the text glyph atlas and the Phosphor icon atlas each own one.
pub(super) struct MsdfTextureGpu {
    texture: wgpu::Texture,
    /// Held only to keep it alive for `bind_group`.
    #[allow(dead_code)]
    sampler: wgpu::Sampler,
    pub(super) bind_group: wgpu::BindGroup,
    /// Atlas resources replaced while encoding the current frame. A newly seen
    /// glyph may grow the atlas between ordered text runs; earlier render passes
    /// still reference the previous bind group and texture until submission.
    pub(super) retired: Vec<(wgpu::Texture, wgpu::Sampler, wgpu::BindGroup)>,
    /// Atlas width last uploaded to the GPU. Starts at 0 so the first `upload`
    /// always writes pixels (the texture is created empty).
    current_size: u32,
    /// Number of packed tiles already uploaded into `texture`. When the atlas
    /// did not grow, only tiles from `uploaded_glyphs..` are sub-rect uploaded.
    uploaded_glyphs: usize,
    /// The atlas [`generation`](MsdfGlyphAtlas::generation) uploaded.
    uploaded_generation: u64,
}

impl MsdfTextureGpu {
    pub(super) fn new(
        device: &wgpu::Device,
        bgl: &wgpu::BindGroupLayout,
        atlas: &MsdfGlyphAtlas,
    ) -> Self {
        let (texture, sampler, _bgl, bind_group) =
            create_msdf_texture_with_bgl(device, bgl, atlas.width(), atlas.height());
        Self {
            texture,
            sampler,
            bind_group,
            retired: Vec::new(),
            current_size: 0,
            uploaded_glyphs: 0,
            uploaded_generation: 0,
        }
    }

    /// (Re)upload the atlas pixels if the CPU atlas changed. Recreates the texture
    /// and bind group when the atlas has grown or moved its tiles (lists already
    /// encoded this frame still draw from the texture they were prepared for);
    /// otherwise uploads only newly packed tile sub-rects to avoid reallocating
    /// and transferring the whole atlas.
    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bgl: &wgpu::BindGroupLayout,
        atlas: &mut MsdfGlyphAtlas,
    ) {
        if atlas.width() != self.current_size || atlas.generation() != self.uploaded_generation {
            let (texture, sampler, _bgl, bind_group) =
                create_msdf_texture_with_bgl(device, bgl, atlas.width(), atlas.height());
            let old_texture = std::mem::replace(&mut self.texture, texture);
            let old_sampler = std::mem::replace(&mut self.sampler, sampler);
            let old_bind_group = std::mem::replace(&mut self.bind_group, bind_group);
            self.retired
                .push((old_texture, old_sampler, old_bind_group));
            self.current_size = atlas.width();
            let _ = atlas.take_dirty();
            self.write_pixels(queue, atlas);
            self.uploaded_glyphs = atlas.glyph_count();
            self.uploaded_generation = atlas.generation();
        } else if atlas.take_dirty() {
            if self.uploaded_glyphs <= atlas.glyph_count() {
                for g in atlas.glyphs_from(self.uploaded_glyphs) {
                    let r = g.region;
                    if r.w == 0 || r.h == 0 {
                        continue;
                    }
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &self.texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d {
                                x: r.x,
                                y: r.y,
                                z: 0,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        &g.rgba,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(4 * r.w),
                            rows_per_image: Some(r.h),
                        },
                        wgpu::Extent3d {
                            width: r.w,
                            height: r.h,
                            depth_or_array_layers: 1,
                        },
                    );
                }
                self.uploaded_glyphs = atlas.glyph_count();
            } else {
                self.write_pixels(queue, atlas);
                self.uploaded_glyphs = atlas.glyph_count();
            }
        }
    }

    fn write_pixels(&self, queue: &wgpu::Queue, atlas: &MsdfGlyphAtlas) {
        let pixels = atlas.build_pixel_buffer();
        let w = atlas.width();
        let h = atlas.height();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * w),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
}

fn create_msdf_texture_with_bgl(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::Sampler, (), wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("msdf atlas texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        // Linear (NOT sRGB): MSDF texels are distances, not colors.
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("msdf atlas bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    (texture, sampler, (), bg)
}
