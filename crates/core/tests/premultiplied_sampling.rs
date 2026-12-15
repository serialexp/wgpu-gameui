//! Magnifying a sprite filters between its texels. Stored straight, a texel
//! beside a transparent one (whose colour is black) blends that black in, so
//! every hard edge grows a dark rim. Sprites are stored premultiplied and
//! un-premultiplied after sampling, so a white sprite stays white right up to
//! its edge; a caller's own texture is sampled as the straight colour it is.
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{HeadlessGpu, Image, ImageFit, Placement, Srgb};

const SIZE: u32 = 64;
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// `w`×`h` pixels: white where `opaque(x, y)`, transparent elsewhere.
fn sprite(w: u32, h: u32, opaque: impl Fn(u32, u32) -> bool) -> Vec<u8> {
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .flat_map(|(x, y)| if opaque(x, y) { WHITE } else { CLEAR })
        .collect()
}

/// Drawn over white, a white sprite must leave every pixel white: a darker
/// one is the transparent texels' black filtered in.
fn assert_no_dark_rim(what: &str, pixels: &[u8]) {
    for (i, px) in pixels.as_chunks::<4>().0.iter().enumerate() {
        assert!(
            px[..3].iter().all(|&c| c >= 254),
            "{what}: pixel {} ({}, {}) is {px:?}, darker than the white sprite",
            i,
            i as u32 % SIZE,
            i as u32 / SIZE,
        );
    }
}

fn on_white(gpu: &mut HeadlessGpu, list: &wgpu_gameui::DrawList) -> Vec<u8> {
    gpu.capture_on(list, (SIZE, SIZE), Srgb::new([1.0; 4]))
}

#[test]
fn a_magnified_sprite_has_no_dark_rim_at_its_transparent_edge() {
    let Some(mut gpu) = HeadlessGpu::new() else {
        return;
    };
    let atlas = gpu.renderer().create_atlas(256);
    // Left half white, right half transparent.
    let pixels = sprite(4, 4, |x, _| x < 2);
    for (what, placement) in [("own", Placement::Own), ("atlas", Placement::Atlas(atlas))] {
        let id = gpu
            .renderer()
            .load_sprite_rgba8(what, 4, 4, pixels.clone(), placement)
            .unwrap();
        let mut list = gpu.draw_list();
        Image::sprite(id)
            .fit(ImageFit::Stretch)
            .draw(Rect::new(0.0, 0.0, SIZE as f32, SIZE as f32), &mut list);
        assert_no_dark_rim(what, &on_white(&mut gpu, &list));
    }
}

#[test]
fn a_nine_slice_has_no_dark_rim_where_its_centre_stretches_over_an_edge() {
    let Some(mut gpu) = HeadlessGpu::new() else {
        return;
    };
    // A white 1 px frame round a centre whose right half is transparent.
    let pixels = sprite(8, 8, |x, y| x == 0 || y == 0 || x == 7 || y == 7 || x < 4);
    let id = gpu
        .renderer()
        .load_sprite_rgba8("frame", 8, 8, pixels, Placement::Own)
        .unwrap();
    gpu.renderer()
        .register_nine_slice("frame", id, [1, 1, 1, 1]);
    let mut list = gpu.draw_list();
    list.nine_slice(0.0, 0.0, SIZE as f32, SIZE as f32, "frame");
    assert_no_dark_rim("nine-slice", &on_white(&mut gpu, &list));
}

#[test]
fn a_callers_texture_is_sampled_as_its_straight_colour() {
    let Some(mut gpu) = HeadlessGpu::new() else {
        return;
    };
    let device = gpu.device().clone();
    let queue = gpu.queue().clone();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("straight external"),
        size: wgpu::Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    // Mid grey at half opacity, straight: read as premultiplied it would
    // come out twice as bright.
    let grey = [128u8, 128, 128, 128].repeat(4);
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &grey,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(8),
            rows_per_image: Some(2),
        },
        wgpu::Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        },
    );
    let view = texture.create_view(&Default::default());
    let id = gpu
        .renderer()
        .register_texture_view(&device, "grey", &view, 2, 2)
        .unwrap();
    let mut list = gpu.draw_list();
    Image::sprite(id)
        .fit(ImageFit::Stretch)
        .draw(Rect::new(0.0, 0.0, 16.0, 16.0), &mut list);
    let sampled = gpu.capture(&list, (16, 16));
    // The same straight colour as a plain fill, blended the same way.
    let mut list = gpu.draw_list();
    let grey = 128.0 / 255.0;
    list.rounded_rect(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        0.0,
        [grey, grey, grey, grey],
    );
    let filled = gpu.capture(&list, (16, 16));
    let at = (8 * 16 + 8) * 4;
    let (got, want) = (&sampled[at..at + 4], &filled[at..at + 4]);
    for (g, w) in got.iter().zip(want) {
        assert!(g.abs_diff(*w) <= 2, "sampled {got:?}, the fill is {want:?}");
    }
}
