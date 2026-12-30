//! Rendering the gallery's pages and saving their images.

use super::*;

/// Most canvas rows rendered in one page. Well inside every adapter's texture
/// limit, and pages split between sections, so the gallery can grow without
/// bound as long as no single section is taller than this.
pub(super) const PAGE_MAX: u32 = 4096;
/// Margin around a section image, in pixels.
pub(super) const SECTION_MARGIN: u32 = 10;
/// Margin around a cell image, in pixels. Smaller than `SECTION_MARGIN`, so a
/// cell's image fits in its section's page.
pub(super) const CELL_MARGIN: u32 = 6;

/// One rendered horizontal strip of the canvas, starting `top` rows down.
pub(super) struct GalleryPage {
    top: u32,
    pub(super) img: image::RgbaImage,
}

/// Keep an exact component name for focused visual verification. Remap cell
/// section indexes so the same save path works for filtered and full galleries.
pub(super) fn filter_gallery(
    sections: &mut Vec<GallerySection>,
    cells: &mut Vec<GalleryCell>,
    name: &str,
) {
    let mut remap = vec![None; sections.len()];
    let mut next = 0;
    for (i, section) in sections.iter().enumerate() {
        if section.component == name {
            remap[i] = Some(next);
            next += 1;
        }
    }
    assert!(next > 0, "unknown gallery component {name:?}");
    sections.retain(|section| section.component == name);
    cells.retain_mut(|cell| {
        if let Some(index) = remap[cell.section] {
            cell.section = index;
            true
        } else {
            false
        }
    });
}

#[test]
pub(super) fn component_filter_matches_exactly_and_remaps_cells() {
    let mut sections = vec![
        GallerySection {
            category: Category::Data,
            component: "LineChartExtra",
            subtitle: "",
            claims: Vec::new(),
            top: 0.0,
            bottom: 10.0,
        },
        GallerySection {
            category: Category::Data,
            component: "LineChart",
            subtitle: "",
            claims: Vec::new(),
            top: 10.0,
            bottom: 20.0,
        },
    ];
    let mut cells = vec![
        GalleryCell::new(0, "other", Rect::new(0.0, 0.0, 10.0, 10.0), 10.0),
        GalleryCell::new(1, "kept", Rect::new(0.0, 10.0, 10.0, 10.0), 10.0),
    ];
    filter_gallery(&mut sections, &mut cells, "LineChart");
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].component, "LineChart");
    assert_eq!(cells.len(), 1);
    assert_eq!((cells[0].section, cells[0].label.as_str()), (0, "kept"));
}

/// Everything `render_gallery_page` draws: the widget layers, plus the
/// backdrop-blur demo (a stand-in game scene blurred into `blur_rect`, with a
/// crisp panel on top).
pub(super) struct GalleryScene<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) format: wgpu::TextureFormat,
    /// The theme background, as a clear value for this renderer's target.
    pub(super) clear: Srgb,
    pub(super) layers: &'a LayerStack,
    pub(super) backdrop: &'a DrawList,
    pub(super) blur_rect: Rect,
    pub(super) panel: &'a DrawList,
}

/// The canvas area a section's image shows, before its margin.
pub(super) fn section_rect(section: &GallerySection) -> Rect {
    Rect::new(
        20.0,
        section.top,
        (W - 40) as f32,
        section.bottom - section.top,
    )
}

/// The canvas rows a section's image covers, margin included — the same rows
/// `crop_with_margin` cuts.
pub(super) fn section_rows(section: &GallerySection) -> (u32, u32) {
    let rect = section_rect(section);
    let top = (rect.y.floor().max(0.0) as u32).saturating_sub(SECTION_MARGIN);
    let bottom = rect.bottom().ceil().max(0.0) as u32 + SECTION_MARGIN;
    (top, bottom)
}

/// Split the canvas into pages of at most `PAGE_MAX` rows, each holding whole
/// sections: `(top, bottom)` row ranges, in canvas order.
pub(super) fn page_spans(sections: &[GallerySection]) -> Vec<(u32, u32)> {
    let mut spans = Vec::new();
    let mut page: Option<(u32, u32)> = None;
    for section in sections {
        let (top, bottom) = section_rows(section);
        assert!(
            bottom - top <= PAGE_MAX,
            "gallery section {}/{} is {}px tall, over the {PAGE_MAX}px page; split it",
            section.category.name(),
            section.component,
            bottom - top
        );
        page = Some(match page {
            Some((page_top, page_bottom)) if bottom - page_top <= PAGE_MAX => {
                (page_top, page_bottom.max(bottom))
            }
            Some(full) => {
                spans.push(full);
                (top, bottom)
            }
            None => (top, bottom),
        });
    }
    spans.extend(page);
    spans
}

/// A `W`-wide render target (or backdrop) texture, `height` rows tall.
pub(super) fn page_texture(
    scene: &GalleryScene,
    label: &str,
    height: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    scene.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: W,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: scene.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
        view_formats: &[],
    })
}

/// Clear `view` to `clear` (the renderer loads, rather than clears, its
/// target). The gallery's targets are all `Rgba8Unorm`, so they take an
/// [`Srgb`] and a value built for a linear-light target won't compile here.
pub(super) fn clear_view(
    encoder: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    clear: Srgb,
) {
    let color = clear.color();
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("gallery clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(color),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

/// Render canvas rows `top..bottom` through the renderer's view origin and
/// read them back.
pub(super) fn render_gallery_page(
    ui: &mut UiRenderer,
    scene: &GalleryScene,
    top: u32,
    bottom: u32,
) -> GalleryPage {
    let (device, queue) = (scene.device, scene.queue);
    let h = bottom - top;
    let viewport = (W, h);
    ui.set_view_origin(0.0, top as f32);

    let target = page_texture(scene, "gallery page", h, wgpu::TextureUsages::COPY_SRC);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());

    // The blur demo, when its cell is on this page: render the stand-in scene
    // first. It is its own submission, so its own frame for the renderer's
    // arenas.
    let blur = scene.blur_rect;
    let backdrop = (blur.y < bottom as f32 && blur.bottom() > top as f32).then(|| {
        let tex = page_texture(scene, "blur scene", h, wgpu::TextureUsages::TEXTURE_BINDING);
        let backdrop_view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("scene encoder"),
        });
        ui.begin_frame();
        clear_view(
            &mut encoder,
            &backdrop_view,
            Srgb::new([0.05, 0.06, 0.10, 1.0]),
        );
        ui.render(
            device,
            queue,
            &mut encoder,
            &backdrop_view,
            viewport,
            1.0,
            scene.backdrop,
        );
        queue.submit(Some(encoder.finish()));
        backdrop_view
    });

    // bytes_per_row must be 256-aligned for wgpu copy.
    let row_stride = W * 4;
    let bytes_per_row = (row_stride + 255) & !255;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gallery readback"),
        size: (bytes_per_row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gallery encoder"),
    });
    // Everything from here to the `queue.submit` below — the widget stack, the
    // blurred backdrop and the PAUSED panel — is one submission, hence one
    // frame (see `UiRenderer::begin_frame`).
    ui.begin_frame();
    clear_view(&mut encoder, &view, scene.clear);
    ui.render_layers(
        device,
        queue,
        &mut encoder,
        &view,
        viewport,
        1.0,
        scene.layers,
    );
    if let Some(backdrop_view) = &backdrop {
        // Blur the scene into the reserved cell (a darkening scrim tint), then
        // draw the crisp panel on top.
        ui.blur_backdrop(
            device,
            queue,
            &mut encoder,
            &view,
            &Backdrop {
                view: backdrop_view,
                size: viewport,
                encoding: ColorEncoding::Srgb,
            },
            blur,
            viewport,
            1.0,
            &BlurParams {
                radius: 9.0,
                downsample: 2,
                tint: [0.62, 0.64, 0.72, 1.0],
            },
        );
        ui.render(
            device,
            queue,
            &mut encoder,
            &view,
            viewport,
            1.0,
            scene.panel,
        );
    }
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
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    ui.set_view_origin(0.0, 0.0);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("failed to wait for the GPU");
    let data = slice
        .get_mapped_range()
        .expect("failed to read the mapped readback buffer");

    // De-pad: the GPU buffer rows are 256-aligned (`bytes_per_row`), but a
    // tightly-packed RGBA image expects `row_stride` (W*4) per row. Copy each
    // row's real bytes, dropping the alignment padding — otherwise every row
    // drifts by the padding amount and the image shears diagonally.
    let row_stride = row_stride as usize;
    let bpr = bytes_per_row as usize;
    let mut pixels = Vec::with_capacity(row_stride * h as usize);
    for row in 0..h as usize {
        let start = row * bpr;
        pixels.extend_from_slice(&data[start..start + row_stride]);
    }
    let img = image::RgbaImage::from_raw(W, h, pixels).expect("image from raw");
    GalleryPage { top, img }
}

/// Cut canvas `rect`, grown by `margin`, out of the page that holds it.
pub(super) fn crop_with_margin(pages: &[GalleryPage], rect: Rect, margin: u32) -> image::RgbaImage {
    let left = (rect.x.floor().max(0.0) as u32).saturating_sub(margin);
    let top = (rect.y.floor().max(0.0) as u32).saturating_sub(margin);
    let right = (rect.right().ceil().max(0.0) as u32 + margin).min(W);
    let bottom = rect.bottom().ceil().max(0.0) as u32 + margin;
    assert!(right > left && bottom > top, "gallery crop is empty");
    let page = pages
        .iter()
        .find(|page| page.top <= top && bottom <= page.top + page.img.height())
        .unwrap_or_else(|| panic!("gallery crop rows {top}..{bottom} span two pages"));
    image::imageops::crop_imm(&page.img, left, top - page.top, right - left, bottom - top)
        .to_image()
}

/// One theme the gallery renders in.
pub(super) struct GalleryTheme {
    /// Its directory under the output directory, and its key on the index
    /// page: lowercase ASCII.
    pub(super) dir: &'static str,
    /// Its name as the index page shows it.
    pub(super) label: String,
    pub(super) theme: Theme,
}

/// The themes the gallery renders in, the first being the one the index
/// page opens on: Overlay (the default) and Forge, or the theme preset in the
/// TOML file `GAMEUI_PRESET` names (which needs `--features preset`) and
/// Forge, the template every preset re-skins.
pub(super) fn gallery_themes() -> Vec<GalleryTheme> {
    let forge = GalleryTheme {
        dir: "forge",
        label: "Forge".to_owned(),
        theme: Theme::forge(),
    };
    let first = match std::env::var_os("GAMEUI_PRESET") {
        None => GalleryTheme {
            dir: "overlay",
            label: "Overlay".to_owned(),
            theme: Theme::overlay(),
        },
        Some(path) => {
            let (label, theme) = load_preset(std::path::Path::new(&path));
            GalleryTheme {
                dir: "preset",
                label,
                theme,
            }
        }
    };
    vec![first, forge]
}

/// The preset in the TOML file at `path`: its name and its theme.
#[cfg(feature = "preset")]
pub(super) fn load_preset(path: &std::path::Path) -> (String, Theme) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read GAMEUI_PRESET {}: {e}", path.display()));
    let preset = wgpu_gameui::ThemePreset::from_toml(&text)
        .unwrap_or_else(|e| panic!("GAMEUI_PRESET {}: {e}", path.display()));
    eprintln!(
        "rendering in preset {:?} from {}",
        preset.name,
        path.display()
    );
    let theme = preset.resolve();
    (preset.name, theme)
}

#[cfg(not(feature = "preset"))]
pub(super) fn load_preset(path: &std::path::Path) -> (String, Theme) {
    panic!(
        "GAMEUI_PRESET={} needs the preset feature: add `--features preset`",
        path.display()
    )
}

/// Where under `test_output/` the gallery writes: `widget_gallery` for the
/// built-in themes, `widget_gallery-<file stem>` for a preset, so rendering a
/// preset never replaces their images.
pub(super) fn gallery_output_name() -> String {
    match std::env::var_os("GAMEUI_PRESET") {
        None => "widget_gallery".to_owned(),
        Some(path) => {
            let path = std::path::Path::new(&path);
            let stem = path.file_stem().unwrap_or(path.as_os_str());
            format!("widget_gallery-{}", stem.to_string_lossy())
        }
    }
}

/// Cut one theme's rendered pages into one image per section
/// (`<group>/<Component>.png`) and one per labeled cell
/// (`<group>/<Component>/<label>.png`) under `output_dir`, and return what
/// was saved for the index page.
pub(super) fn save_gallery_images(
    output_dir: &str,
    pages: &[GalleryPage],
    sections: &[GallerySection],
    cells: &[GalleryCell],
) -> Vec<IndexEntry> {
    let mut seen = std::collections::HashSet::with_capacity(sections.len());
    let mut entries = Vec::with_capacity(sections.len());
    for section in sections {
        let (category, component) = (section.category.name(), section.component);
        assert!(
            section.bottom > section.top,
            "gallery section {category}/{component} is empty"
        );
        assert!(
            seen.insert((section.category, component)),
            "two gallery sections are both {category}/{component}; merge them"
        );
        assert!(
            !component.is_empty() && component.chars().all(|c| c.is_ascii_alphanumeric()),
            "gallery component {component:?} must be a PascalCase name"
        );
        std::fs::create_dir_all(format!("{output_dir}/{category}/{component}"))
            .expect("create gallery image directories");
        let section_img = crop_with_margin(pages, section_rect(section), SECTION_MARGIN);
        let file = format!("{category}/{component}.png");
        section_img
            .save(format!("{output_dir}/{file}"))
            .expect("save gallery section PNG");
        let own = format!("{category}/{component}");
        let mut forge_ids: Vec<String> = FORGE.contains(&own).then_some(own).into_iter().collect();
        for id in &section.claims {
            if !forge_ids.iter().any(|claimed| claimed == id) {
                forge_ids.push((*id).to_owned());
            }
        }
        entries.push(IndexEntry {
            category: section.category,
            component,
            subtitle: section.subtitle,
            forge_ids,
            file,
            size: section_img.dimensions(),
            cells: Vec::new(),
        });
    }

    // Per section, a repeated label gets a `-2`, `-3`, … suffix.
    let mut stem_counts = std::collections::HashMap::new();
    for cell in cells {
        let entry = &mut entries[cell.section];
        let count = stem_counts
            .entry((cell.section, cell.file_stem.as_str()))
            .or_insert(0usize);
        *count += 1;
        let stem = if *count == 1 {
            cell.file_stem.clone()
        } else {
            format!("{}-{}", cell.file_stem, *count)
        };
        let file = format!("{}/{}/{stem}.png", entry.category.name(), entry.component);
        let cell_img = crop_with_margin(pages, cell.rect, CELL_MARGIN);
        cell_img
            .save(format!("{output_dir}/{file}"))
            .expect("save gallery cell PNG");
        entry.cells.push(IndexCell {
            label: cell.label.clone(),
            file,
            size: cell_img.dimensions(),
        });
    }

    let claimed: std::collections::HashSet<&str> = entries
        .iter()
        .flat_map(|e| e.forge_ids.iter().map(String::as_str))
        .collect();
    let covered = claimed.len();
    let forge_total = FORGE.components.len();
    eprintln!(
        "wrote {} section and {} cell images to {output_dir} \
         ({covered} of {forge_total} Forge components)",
        sections.len(),
        cells.len()
    );
    entries
}
