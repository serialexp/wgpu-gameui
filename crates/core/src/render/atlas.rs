//! Dynamic sprite texture atlas with shelf rectangle packing.
//!
//! Sprites are uploaded as RGBA8 byte slices and packed into a single GPU texture.
//! When a sprite doesn't fit, the atlas grows (1024 -> 2048 -> ... up to the
//! maximum size it was created with) and re-uploads all stored pixels; a sprite
//! that fits uploads its own cell alone ([`SpriteAtlas::take_upload`]). Sprites are
//! addressed by an opaque [`AtlasSlot`]; naming them, and choosing which atlas (if
//! any) a sprite goes into, is the renderer's job (`render::textures`). UV
//! coordinates are stored as pixel rects and converted to UV space at query time so
//! they remain valid when the atlas grows.
//!
//! ## Bilinear bleed prevention
//!
//! Each sprite occupies a `(w + 2) x (h + 2)` cell in the atlas, with the sprite
//! content placed at offset `(1, 1)` inside the cell. The 1-pixel halo around every
//! sprite is filled with replicated edge pixels at upload time (see
//! [`SpriteAtlas::build_cell`]) so bilinear sampling at the sprite's
//! boundary reads `(edge, edge)` instead of `(edge, transparent_gutter)`. Without
//! this, every non-corner sprite would visibly darken / fade at its edges under
//! [`wgpu::FilterMode::Linear`] sampling.
//!
//! ## Algorithm
//!
//! Shelf packer: each shelf has a fixed height, a sprite is placed on the first
//! shelf with enough remaining width and height capacity. New shelves open at
//! `next_shelf_y` when no existing shelf fits. O(N * shelves) per insert, fast
//! enough for hundreds of UI sprites and trivial to reason about.

/// A sprite's place within one atlas. Stable until the sprite is removed.
pub type AtlasSlot = u32;

/// Initial atlas dimensions (or the maximum, when that is smaller).
pub(crate) const INITIAL_ATLAS_SIZE: u32 = 1024;
/// Maximum dimensions of an atlas made with [`SpriteAtlas::new`].
pub(crate) const MAX_ATLAS_SIZE: u32 = 4096;
/// Halo (replicated-edge gutter) width on each side of a sprite, in pixels.
const SPRITE_HALO: u32 = 1;

/// A region within the atlas, in pixel coordinates. Refers to the *content* rect
/// — the surrounding 1-pixel halo is implicit and never sampled directly.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct AtlasRegion {
    /// X offset of the content rect within the atlas, in pixels.
    pub x: u32,
    /// Y offset of the content rect within the atlas, in pixels.
    pub y: u32,
    /// Content width in pixels.
    pub w: u32,
    /// Content height in pixels.
    pub h: u32,
}

impl AtlasRegion {
    /// Convert pixel rect to UV coordinates given the atlas size.
    pub fn uv(&self, atlas_w: u32, atlas_h: u32) -> [f32; 4] {
        let aw = atlas_w as f32;
        let ah = atlas_h as f32;
        [
            self.x as f32 / aw,
            self.y as f32 / ah,
            (self.x + self.w) as f32 / aw,
            (self.y + self.h) as f32 / ah,
        ]
    }
}

/// What [`SpriteAtlas::compact`] did.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Compaction {
    /// Every sprite is where it was: nothing had been removed, or repacking
    /// put each back in its place. Nothing is uploaded again.
    Unchanged,
    /// Sprites moved, and the atlas is uploaded again.
    Moved,
    /// The repacked sprites would not fit, so the atlas keeps the layout it
    /// had.
    DidNotFit,
}

/// What the GPU texture of a [`SpriteAtlas`] lacks since the last
/// [`take_upload`](SpriteAtlas::take_upload).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtlasUpload {
    /// It has every live sprite.
    Nothing,
    /// The cells of these new sprites ([`SpriteAtlas::build_cell`]); every
    /// other sprite is where it was.
    Sprites(Vec<AtlasSlot>),
    /// All of it ([`SpriteAtlas::build_pixel_buffer`]): it is new, it grew, or
    /// its sprites moved.
    Everything,
}

/// A sprite's cell: its content and the halo around it, in atlas pixels.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtlasCell {
    /// X offset of the cell within the atlas.
    pub x: u32,
    /// Y offset of the cell within the atlas.
    pub y: u32,
    /// Cell width: the sprite's and a pixel on each side.
    pub w: u32,
    /// Cell height: the sprite's and a pixel above and below.
    pub h: u32,
}

#[derive(Clone)]
struct Shelf {
    y: u32,
    /// Cell height (sprite height + 2 * SPRITE_HALO).
    height: u32,
    cursor_x: u32,
}

#[derive(Clone)]
struct StoredSprite {
    region: AtlasRegion,
    /// Sprite RGBA8 pixels (region.w * region.h * 4) — content only, no halo.
    pixels: Vec<u8>,
    /// Added since the last [`SpriteAtlas::take_upload`].
    new: bool,
}

impl StoredSprite {
    fn cell(&self) -> AtlasCell {
        AtlasCell {
            x: self.region.x - SPRITE_HALO,
            y: self.region.y - SPRITE_HALO,
            w: self.region.w + 2 * SPRITE_HALO,
            h: self.region.h + 2 * SPRITE_HALO,
        }
    }

    /// Write the cell into `buf` from byte `start`, its rows `stride` bytes
    /// apart: the content, and its edge pixels again in the halo around it, so
    /// bilinear sampling at the content's edge reads the sprite's own colour
    /// and not a neighbour's or the empty atlas'.
    fn write_cell(&self, buf: &mut [u8], start: usize, stride: usize) {
        let row_bytes = self.region.w as usize * 4;
        let last_row = self.region.h as usize - 1;
        let halo = SPRITE_HALO as usize;
        for row in 0..self.region.h as usize + 2 * halo {
            let src = row.saturating_sub(halo).min(last_row) * row_bytes;
            let src = &self.pixels[src..src + row_bytes];
            let dst = &mut buf[start + row * stride..][..row_bytes + 2 * halo * 4];
            let (left, rest) = dst.split_at_mut(halo * 4);
            let (content, right) = rest.split_at_mut(row_bytes);
            left.copy_from_slice(&src[..4]);
            content.copy_from_slice(src);
            right.copy_from_slice(&src[row_bytes - 4..]);
        }
    }
}

/// Dynamic atlas. CPU-side state is the source of truth; the GPU texture is
/// written when sprites are added, and whole when the atlas grows or repacks.
pub struct SpriteAtlas {
    width: u32,
    height: u32,
    /// The size the atlas may grow to, on both axes.
    max_size: u32,
    shelves: Vec<Shelf>,
    next_shelf_y: u32,
    /// Indexed by `AtlasSlot`. `None` slots are **tombstones** — sprites that were
    /// [`remove`](Self::remove)d. The slot index is the sprite's permanent id, so
    /// removing a sprite never shifts or renumbers the others (live slots held
    /// elsewhere stay valid). Tombstone slots are recycled by [`insert`](Self::insert)
    /// via [`free_list`](Self::free_list "structfield"), and their shelf footprint
    /// is reclaimed by [`compact`](Self::compact).
    sprites: Vec<Option<StoredSprite>>,
    /// Tombstoned slot indices available for reuse by [`insert`](Self::insert),
    /// keeping the `sprites` `Vec` from growing without bound under churn.
    free_list: Vec<AtlasSlot>,
    /// A sprite was removed since the shelves were last packed, so its place on
    /// them is lost until [`compact`](Self::compact) packs them again.
    fragmented: bool,
    /// Some stored sprite is `new`.
    any_new: bool,
    /// The GPU texture has to be written whole.
    upload_all: bool,
}

impl SpriteAtlas {
    /// Create an empty atlas that may grow to 4096 pixels a side, to be
    /// uploaded whole.
    pub fn new() -> Self {
        Self::with_max_size(MAX_ATLAS_SIZE)
    }

    /// Create an empty atlas that may grow to `max_size` on each axis (at least
    /// one pixel), to be uploaded whole.
    pub fn with_max_size(max_size: u32) -> Self {
        let max_size = max_size.max(1);
        let initial = INITIAL_ATLAS_SIZE.min(max_size);
        Self {
            width: initial,
            height: initial,
            max_size,
            shelves: Vec::new(),
            next_shelf_y: 0,
            sprites: Vec::new(),
            free_list: Vec::new(),
            fragmented: false,
            any_new: false,
            upload_all: true,
        }
    }

    /// The size the atlas may grow to, on both axes.
    pub fn max_size(&self) -> u32 {
        self.max_size
    }

    /// Live sprites in the atlas.
    pub fn len(&self) -> usize {
        self.sprites.len() - self.free_list.len()
    }

    /// Whether the atlas holds no live sprite.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether a `w`×`h` sprite could fit in this atlas at all, if it were empty
    /// and fully grown.
    pub fn could_fit(&self, w: u32, h: u32) -> bool {
        w + 2 * SPRITE_HALO <= self.max_size && h + 2 * SPRITE_HALO <= self.max_size
    }

    /// Current atlas width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Current atlas height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The content region for a sprite id, or `None` if the id is unknown (out
    /// of range) or the slot has been [`remove`](Self::remove)d (tombstoned).
    pub fn region(&self, id: AtlasSlot) -> Option<AtlasRegion> {
        self.sprites
            .get(id as usize)
            .and_then(|slot| slot.as_ref().map(|s| s.region))
    }

    /// Insert a sprite. Returns its new slot, or `None` when it doesn't fit even
    /// after growing to the maximum size (the atlas is then left as it was,
    /// apart from having grown).
    ///
    /// A previously [`remove`](Self::remove)d slot is recycled if one is
    /// available, so the slot space does not grow without bound under
    /// load-then-unload churn.
    pub fn insert(&mut self, w: u32, h: u32, pixels: Vec<u8>) -> Option<AtlasSlot> {
        assert_eq!(
            pixels.len(),
            (w * h * 4) as usize,
            "sprite pixel buffer size mismatch"
        );

        // Try to place; grow until success.
        let region = loop {
            if let Some(r) = self.try_place(w, h) {
                break r;
            }
            if !self.try_grow() {
                return None;
            }
        };

        let stored = StoredSprite {
            region,
            pixels,
            new: true,
        };
        // Reuse a tombstoned slot if one is free; otherwise append. Either way the
        // slot index is the sprite's stable id.
        let id = if let Some(recycled) = self.free_list.pop() {
            self.sprites[recycled as usize] = Some(stored);
            recycled
        } else {
            let id = self.sprites.len() as AtlasSlot;
            self.sprites.push(Some(stored));
            id
        };
        self.any_new = true;
        Some(id)
    }

    /// Drop a sprite by id, tombstoning its slot so the index can be recycled by
    /// a later [`insert`](Self::insert) and its shelf footprint reclaimed by
    /// [`compact`](Self::compact). Frees the CPU-side pixel buffer immediately.
    /// Nothing is uploaded for it: the GPU texture keeps the old pixels, which
    /// no live sprite samples, until another sprite's cell is written over them.
    ///
    /// Returns `true` if the sprite was present and removed, `false` if the id is
    /// out of range or already a tombstone.
    ///
    /// **Slot stability:** this never shifts or renumbers other sprites. Any
    /// live slot issued before this call remains valid; only the removed one
    /// becomes a tombstone (its [`region`](Self::region) now returns `None`).
    pub fn remove(&mut self, id: AtlasSlot) -> bool {
        let Some(slot) = self.sprites.get_mut(id as usize) else {
            return false;
        };
        if slot.take().is_none() {
            return false; // already a tombstone
        }
        self.free_list.push(id);
        self.fragmented = true;
        true
    }

    /// Reclaim shelf fragmentation left by [`remove`](Self::remove) by repacking
    /// every live sprite into fresh contiguous shelves, preserving each sprite's
    /// slot (index). Tombstoned slots are skipped and keep their index (a
    /// later [`insert`](Self::insert) recycles them).
    ///
    /// Safe to call at any time: atlas regions are pixel rects re-derived into
    /// UVs every render frame, and moved sprites are uploaded again with the
    /// whole atlas, so reassigning regions here is picked up automatically —
    /// exactly the invariant growing the atlas already relies on. Does
    /// nothing when no sprite was removed since the last time.
    ///
    /// The sprites are repacked tallest first, which fills shelves better than
    /// the order they arrived in, but shelf packing is no perfect fit: a set
    /// that fit as it arrived may not fit repacked. Then the atlas keeps the
    /// layout it had ([`Compaction::DidNotFit`]).
    ///
    /// The atlas is uploaded again only when a sprite moved: compacting again with nothing removed since repacks every
    /// sprite where it was and is [`Compaction::Unchanged`].
    pub fn compact(&mut self) -> Compaction {
        // Nothing to reclaim if nothing was removed since the last time. (Not
        // the same as having no tombstones: a sprite in a recycled slot has a
        // place of its own, and the removed one's is still lost.)
        if !self.fragmented {
            return Compaction::Unchanged;
        }
        // Snapshot the live sprites (index + dims) up front: repacking mutates
        // `self` (the shelves), which would alias a live iterator over
        // `self.sprites`. Owned data here, no outstanding borrow in the loop.
        let mut live: Vec<(AtlasSlot, u32, u32)> = self
            .sprites
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                slot.as_ref()
                    .map(|s| (i as AtlasSlot, s.region.w, s.region.h))
            })
            .collect();
        live.sort_by_key(|&(_, w, h)| std::cmp::Reverse((h, w)));

        let before = (
            std::mem::take(&mut self.shelves),
            self.next_shelf_y,
            self.width,
            self.height,
            self.upload_all,
        );
        self.next_shelf_y = 0;
        let mut placed = Vec::with_capacity(live.len());
        for (id, w, h) in live {
            let region = loop {
                if let Some(r) = self.try_place(w, h) {
                    break Some(r);
                }
                if !self.try_grow() {
                    break None;
                }
            };
            match region {
                Some(region) => placed.push((id, region)),
                None => {
                    (
                        self.shelves,
                        self.next_shelf_y,
                        self.width,
                        self.height,
                        self.upload_all,
                    ) = before;
                    return Compaction::DidNotFit;
                }
            }
        }
        self.fragmented = false;
        let mut moved = false;
        for (id, region) in placed {
            // The slot is still live (compaction doesn't tombstone anything).
            let sprite = self.sprites[id as usize].as_mut().unwrap();
            moved |= sprite.region != region;
            sprite.region = region;
        }
        if !moved {
            return Compaction::Unchanged;
        }
        self.upload_all = true;
        Compaction::Moved
    }

    fn try_place(&mut self, w: u32, h: u32) -> Option<AtlasRegion> {
        // Each sprite reserves a (w + 2*halo) x (h + 2*halo) cell so its 1px
        // replicated-edge halo can sit inside the cell without colliding with the
        // neighbours' halos.
        let cell_w = w + 2 * SPRITE_HALO;
        let cell_h = h + 2 * SPRITE_HALO;

        if cell_w > self.width {
            return None;
        }

        // First-fit on existing shelves.
        for shelf in &mut self.shelves {
            if shelf.height >= cell_h && shelf.cursor_x + cell_w <= self.width {
                let region = AtlasRegion {
                    x: shelf.cursor_x + SPRITE_HALO,
                    y: shelf.y + SPRITE_HALO,
                    w,
                    h,
                };
                shelf.cursor_x += cell_w;
                return Some(region);
            }
        }

        // Open a new shelf.
        if self.next_shelf_y + cell_h <= self.height {
            let shelf = Shelf {
                y: self.next_shelf_y,
                height: cell_h,
                cursor_x: cell_w,
            };
            let region = AtlasRegion {
                x: SPRITE_HALO,
                y: shelf.y + SPRITE_HALO,
                w,
                h,
            };
            self.next_shelf_y += cell_h;
            self.shelves.push(shelf);
            return Some(region);
        }

        None
    }

    fn try_grow(&mut self) -> bool {
        let new_size = (self.width.max(self.height) * 2).min(self.max_size);
        if new_size == self.width && new_size == self.height {
            return false;
        }
        self.width = new_size;
        self.height = new_size;
        // Existing shelves and regions remain valid (origin at top-left); UVs are
        // recomputed from pixel rects against the new size, so nothing needs
        // rebinning. The texture data must be re-uploaded though.
        self.upload_all = true;
        true
    }

    /// What the GPU texture lacks, which the caller now writes: asked again
    /// straight away, it is [`AtlasUpload::Nothing`].
    pub fn take_upload(&mut self) -> AtlasUpload {
        let all = std::mem::take(&mut self.upload_all);
        if !std::mem::take(&mut self.any_new) {
            return if all {
                AtlasUpload::Everything
            } else {
                AtlasUpload::Nothing
            };
        }
        let mut slots = Vec::new();
        for (slot, sprite) in self.sprites.iter_mut().enumerate() {
            if let Some(sprite) = sprite
                && std::mem::take(&mut sprite.new)
                && !all
            {
                slots.push(slot as AtlasSlot);
            }
        }
        if all {
            AtlasUpload::Everything
        } else if slots.is_empty() {
            // Every new sprite was removed again.
            AtlasUpload::Nothing
        } else {
            AtlasUpload::Sprites(slots)
        }
    }

    /// Put a sprite's cell into `buf` (cleared first) as packed RGBA8 rows, and
    /// return where in the atlas it goes, or `None` for an unknown or removed
    /// sprite. The cell is the sprite and its edge pixels again, 1 pixel into
    /// the halo around it.
    pub fn build_cell(&self, id: AtlasSlot, buf: &mut Vec<u8>) -> Option<AtlasCell> {
        let sprite = self.sprites.get(id as usize)?.as_ref()?;
        let cell = sprite.cell();
        let stride = cell.w as usize * 4;
        buf.clear();
        buf.resize(stride * cell.h as usize, 0);
        sprite.write_cell(buf, 0, stride);
        Some(cell)
    }

    /// The full atlas as a single packed RGBA8 buffer of size width*height*4:
    /// every live sprite's cell (see [`build_cell`](Self::build_cell)), and
    /// zeroes between them.
    pub fn build_pixel_buffer(&self) -> Vec<u8> {
        let stride = self.width as usize * 4;
        let mut buf = vec![0u8; stride * self.height as usize];
        for sprite in self.sprites.iter().flatten() {
            let cell = sprite.cell();
            let start = cell.y as usize * stride + cell.x as usize * 4;
            sprite.write_cell(&mut buf, start, stride);
        }
        buf
    }
}

impl Default for SpriteAtlas {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_disjoint_regions() {
        let mut atlas = SpriteAtlas::new();
        let pixels = vec![255u8; 16 * 16 * 4];
        let a = atlas.insert(16, 16, pixels.clone()).unwrap();
        let b = atlas.insert(16, 16, pixels.clone()).unwrap();
        let c = atlas.insert(16, 16, pixels.clone()).unwrap();

        let ra = atlas.region(a).unwrap();
        let rb = atlas.region(b).unwrap();
        let rc = atlas.region(c).unwrap();
        // Distinct positions
        assert!(ra != rb && rb != rc);
        // Same shelf (y), increasing x
        assert_eq!(ra.y, rb.y);
        assert!(ra.x < rb.x);
    }

    #[test]
    fn a_full_atlas_refuses_a_sprite_instead_of_panicking() {
        // 128 is room for one 100x100 cell (102 with its halo) per shelf and
        // one shelf: the second sprite cannot go anywhere.
        let mut atlas = SpriteAtlas::with_max_size(128);
        assert_eq!(
            atlas.width(),
            128,
            "starts at its maximum when that is small"
        );
        let pixels = vec![0u8; 100 * 100 * 4];
        let first = atlas.insert(100, 100, pixels.clone()).unwrap();
        assert_eq!(atlas.insert(100, 100, pixels.clone()), None);
        // The refusal left the first sprite alone, and a small one still fits
        // beside it.
        assert!(atlas.region(first).is_some());
        assert!(atlas.insert(16, 16, vec![0u8; 16 * 16 * 4]).is_some());
        assert!(atlas.could_fit(126, 126));
        assert!(!atlas.could_fit(127, 1), "the halo needs room too");
    }

    #[test]
    fn an_atlas_grows_no_further_than_its_maximum() {
        let mut atlas = SpriteAtlas::with_max_size(2048);
        let pixels = vec![0u8; 1000 * 1000 * 4];
        for _ in 0..4 {
            atlas.insert(1000, 1000, pixels.clone()).unwrap();
        }
        assert_eq!((atlas.width(), atlas.height()), (2048, 2048));
        assert_eq!(atlas.insert(1000, 1000, pixels.clone()), None);
        assert_eq!(atlas.width(), 2048);
    }

    #[test]
    fn grows_when_full() {
        // With 512x512 sprites at INITIAL_ATLAS_SIZE=1024, cell height is 514, so
        // only one shelf fits. The 2nd insert is forced to grow.
        let mut atlas = SpriteAtlas::new();
        let big = 512u32;
        let pixels = vec![0u8; (big * big * 4) as usize];
        let _a = atlas.insert(big, big, pixels.clone()).unwrap();
        assert_eq!(atlas.width(), INITIAL_ATLAS_SIZE);
        let _b = atlas.insert(big, big, pixels.clone()).unwrap();
        // Second insert should have triggered a grow.
        assert!(
            atlas.width() > INITIAL_ATLAS_SIZE,
            "atlas should have grown after second 512x512 insert (was {})",
            atlas.width()
        );
    }

    #[test]
    fn pack_no_overlap() {
        // Stress test: many small sprites of mixed sizes. Verifies regions are
        // disjoint AND have at least 1 pixel of separation in every direction
        // (the halo gutter), which is the real invariant the packer must
        // maintain to prevent bilinear bleed across sprites.
        let mut atlas = SpriteAtlas::new();
        let mut regions = Vec::new();
        for i in 0..50 {
            let s = 16 + (i % 5) * 4;
            let pixels = vec![0u8; (s * s * 4) as usize];
            let id = atlas.insert(s, s, pixels.clone()).unwrap();
            regions.push(atlas.region(id).unwrap());
        }
        for i in 0..regions.len() {
            for j in (i + 1)..regions.len() {
                let a = regions[i];
                let b = regions[j];
                // Treat each region as inflated by 1 pixel in all directions
                // (i.e. its halo). Inflated rects must NOT overlap.
                let ax0 = a.x.saturating_sub(1);
                let ay0 = a.y.saturating_sub(1);
                let ax1 = a.x + a.w + 1;
                let ay1 = a.y + a.h + 1;
                let bx0 = b.x.saturating_sub(1);
                let by0 = b.y.saturating_sub(1);
                let bx1 = b.x + b.w + 1;
                let by1 = b.y + b.h + 1;
                let overlap_x = ax0 < bx1 && bx0 < ax1;
                let overlap_y = ay0 < by1 && by0 < ay1;
                assert!(
                    !(overlap_x && overlap_y),
                    "regions {} and {} (incl. halo) overlap: {:?} vs {:?}",
                    i,
                    j,
                    a,
                    b
                );
            }
        }
    }

    #[test]
    fn halo_is_replicated_at_upload() {
        // Place two sprites of distinctive solid colours adjacent on the same
        // shelf. Verify that the gutter pixel between them carries each
        // sprite's edge colour (NOT zeroes), so bilinear at the boundary won't
        // bleed transparency.
        let mut atlas = SpriteAtlas::new();
        let red = [255u8, 0, 0, 255];
        let green = [0u8, 255, 0, 255];
        let red_pixels: Vec<u8> = red.repeat(8 * 8);
        let green_pixels: Vec<u8> = green.repeat(8 * 8);
        let r_id = atlas.insert(8, 8, red_pixels.clone()).unwrap();
        let g_id = atlas.insert(8, 8, green_pixels.clone()).unwrap();
        let buf = atlas.build_pixel_buffer();
        let stride = (atlas.width() * 4) as usize;
        let read = |x: u32, y: u32| -> [u8; 4] {
            let off = (y as usize) * stride + (x as usize) * 4;
            [buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]
        };

        let r = atlas.region(r_id).unwrap();
        let g = atlas.region(g_id).unwrap();

        // Right halo of red: column at r.x + r.w should be solid red (any row in range).
        for row in 0..r.h {
            assert_eq!(
                read(r.x + r.w, r.y + row),
                red,
                "red right halo not replicated at ({}, {})",
                r.x + r.w,
                r.y + row
            );
        }
        // Left halo of green: column at g.x - 1 should be solid green.
        assert!(g.x >= 1);
        for row in 0..g.h {
            assert_eq!(
                read(g.x - 1, g.y + row),
                green,
                "green left halo not replicated at ({}, {})",
                g.x - 1,
                g.y + row
            );
        }
        // Top halo of red — first row above sprite should be solid red.
        assert!(r.y >= 1);
        for col in 0..r.w {
            assert_eq!(read(r.x + col, r.y - 1), red);
        }
    }

    #[test]
    fn a_sprite_that_fits_uploads_its_cell_alone() {
        let mut atlas = SpriteAtlas::new();
        let sprite = |seed: u8, w: u32, h: u32| -> Vec<u8> {
            (0..w * h * 4).map(|i| seed.wrapping_add(i as u8)).collect()
        };
        let first = atlas.insert(8, 5, sprite(1, 8, 5)).unwrap();
        assert_eq!(atlas.take_upload(), AtlasUpload::Everything, "it is new");
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);
        let mut texture = atlas.build_pixel_buffer();

        // One removed, and one added and removed again, upload nothing.
        assert!(atlas.remove(first));
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);
        let gone = atlas.insert(3, 3, sprite(9, 3, 3)).unwrap();
        assert!(atlas.remove(gone));
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);

        // Two more, one in a slot used before.
        let a = atlas.insert(1, 1, sprite(40, 1, 1)).unwrap();
        let b = atlas.insert(6, 4, sprite(80, 6, 4)).unwrap();
        let AtlasUpload::Sprites(slots) = atlas.take_upload() else {
            panic!("both fit");
        };
        assert_eq!(slots.len(), 2);
        assert!(slots.contains(&a) && slots.contains(&b));

        // Their cells written into the texture as it was make the live
        // sprites' part of it what a whole upload would.
        let whole = atlas.build_pixel_buffer();
        let stride = atlas.width() as usize * 4;
        let mut pixels = Vec::new();
        for slot in slots {
            let cell = atlas.build_cell(slot, &mut pixels).unwrap();
            let row_bytes = cell.w as usize * 4;
            assert_eq!(pixels.len(), row_bytes * cell.h as usize);
            for (row, src) in pixels.chunks(row_bytes).enumerate() {
                let at = (cell.y as usize + row) * stride + cell.x as usize * 4;
                texture[at..at + row_bytes].copy_from_slice(src);
                assert_eq!(&whole[at..at + row_bytes], src);
            }
        }
        // All that is left beside them is the removed sprite's.
        let old = AtlasCell {
            x: 0,
            y: 0,
            w: 10,
            h: 7,
        };
        for (i, (have, want)) in texture.iter().zip(&whole).enumerate() {
            let (x, y) = ((i % stride / 4) as u32, (i / stride) as u32);
            assert!(have == want || (x < old.w && y < old.h), "at {x},{y}");
        }

        // Growing uploads everything, the sprite that made it grow included.
        atlas.insert(1500, 8, sprite(0, 1500, 8)).unwrap();
        assert_eq!(atlas.take_upload(), AtlasUpload::Everything);
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);
        assert_eq!(atlas.build_cell(first + 99, &mut pixels), None);
    }

    #[test]
    fn remove_tombstones_slot() {
        let mut atlas = SpriteAtlas::new();
        let pixels = vec![0u8; 8 * 8 * 4];
        let a = atlas.insert(8, 8, pixels.clone()).unwrap();
        let b = atlas.insert(8, 8, pixels.clone()).unwrap();

        // Removing `a` tombstones its slot.
        assert!(atlas.remove(a));
        assert_eq!(atlas.region(a), None, "tombstoned slot region is None");
        // The other sprite is untouched — its slot still resolves.
        let rb = atlas.region(b);
        assert!(rb.is_some(), "unrelated sprite slot stays valid");

        // Removing an out-of-range id or an already-tombstoned slot is a no-op.
        assert!(!atlas.remove(a), "re-removing a tombstone is a no-op");
        assert!(!atlas.remove(9999), "out-of-range id is a no-op");
    }

    #[test]
    fn slot_reuse_after_remove() {
        let mut atlas = SpriteAtlas::new();
        let pixels = vec![1u8; 8 * 8 * 4];
        let a = atlas.insert(8, 8, pixels.clone()).unwrap();

        assert!(atlas.remove(a));

        // The next insert recycles `a`'s tombstoned slot rather than appending a
        // new index — so the slot space does not grow under churn.
        let b = atlas.insert(8, 8, pixels.clone()).unwrap();
        assert_eq!(b, a, "tombstoned slot index is recycled");
        assert!(atlas.region(b).is_some());
    }

    #[test]
    fn compact_preserves_ids_and_reclaims_shelf_footprint() {
        // 256x256 sprites have a 258x258 cell; at the initial 1024 atlas only
        // floor(1024/258) = 3 shelves fit, so a 4th forces a grow to 2048.
        let mut atlas = SpriteAtlas::new();
        let big = 256u32;
        let pixels = vec![0u8; (big * big * 4) as usize];
        let ids: Vec<_> = (0..4)
            .map(|_| atlas.insert(big, big, pixels.clone()).unwrap())
            .collect();
        let footprint_before = atlas.next_shelf_y;

        // Remove two of the four, leaving shelf fragmentation (the shelf cursor
        // doesn't rewind on remove).
        assert!(atlas.remove(ids[0]));
        assert!(atlas.remove(ids[2]));
        let live: Vec<_> = [ids[1], ids[3]].into_iter().collect();

        assert_eq!(atlas.compact(), Compaction::Moved);

        // All live ids still resolve (index stability — the whole point), with
        // valid, disjoint regions.
        let regions: Vec<_> = live.iter().map(|id| atlas.region(*id).unwrap()).collect();
        for r in &regions {
            assert_eq!(r.w, big);
            assert_eq!(r.h, big);
        }
        for i in 0..regions.len() {
            for j in (i + 1)..regions.len() {
                let a = regions[i];
                let b = regions[j];
                let separate =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(separate, "compacted regions overlap: {a:?} vs {b:?}");
            }
        }
        // The two remaining sprites now pack onto a single shelf, so the shelf
        // footprint (next_shelf_y) shrank dramatically — this is the reclamation.
        assert!(
            atlas.next_shelf_y < footprint_before,
            "compaction should reclaim shelf footprint: {} -> {}",
            footprint_before,
            atlas.next_shelf_y
        );
        assert_eq!(
            atlas.next_shelf_y, 258,
            "two 258-tall cells pack onto one shelf after compaction"
        );

        // Compacted again with nothing removed since, every sprite repacks
        // where it is: nothing moved, nothing to upload.
        assert_eq!(atlas.take_upload(), AtlasUpload::Everything);
        assert_eq!(atlas.compact(), Compaction::Unchanged);
        let again: Vec<_> = live.iter().map(|id| atlas.region(*id).unwrap()).collect();
        assert_eq!(again, regions);
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);
    }

    #[test]
    fn unloading_and_loading_in_turn_never_fills_an_atlas_for_good() {
        // Room for four 30² cells (32 with the halo). Each new sprite takes
        // the slot of the one removed, but a place of its own on a shelf.
        let mut atlas = SpriteAtlas::with_max_size(64);
        let pixels = || vec![0u8; 30 * 30 * 4];
        let kept = atlas.insert(30, 30, pixels()).unwrap();
        let mut current = atlas.insert(30, 30, pixels()).unwrap();
        for turn in 0..20 {
            assert!(atlas.remove(current));
            current = atlas.insert(30, 30, pixels()).unwrap_or_else(|| {
                assert_ne!(atlas.compact(), Compaction::DidNotFit, "turn {turn}");
                atlas.insert(30, 30, pixels()).expect("compacted")
            });
        }
        // With no slot free there is still a place to reclaim.
        assert!(atlas.remove(current));
        atlas.compact();
        let a = atlas.insert(30, 30, pixels()).unwrap();
        assert!(atlas.remove(a));
        let b = atlas.insert(30, 30, pixels()).unwrap();
        assert_eq!((a, atlas.len()), (b, 2), "the slot is used again");
        assert_eq!(atlas.compact(), Compaction::Moved);
        assert!(atlas.region(kept).is_some());
        assert!(atlas.insert(30, 30, pixels()).is_some());
        assert!(atlas.insert(30, 30, pixels()).is_some());
    }

    #[test]
    fn a_repack_that_would_not_fit_keeps_the_layout_it_had() {
        // These fit a 64² atlas in the order they came, but not tallest
        // first (shelf packing is no perfect fit).
        let mut atlas = SpriteAtlas::with_max_size(64);
        let sizes = [(21, 21), (60, 12), (27, 8), (23, 22), (37, 16)];
        let ids: Vec<_> = sizes
            .iter()
            .map(|&(w, h)| atlas.insert(w, h, vec![0; (w * h * 4) as usize]).unwrap())
            .collect();
        let tiny = atlas.insert(1, 1, vec![0; 4]).unwrap();
        assert!(atlas.remove(tiny));
        let before: Vec<_> = ids.iter().map(|&id| atlas.region(id).unwrap()).collect();
        let footprint = atlas.next_shelf_y;
        atlas.take_upload();

        assert_eq!(atlas.compact(), Compaction::DidNotFit);
        let after: Vec<_> = ids.iter().map(|&id| atlas.region(id).unwrap()).collect();
        assert_eq!(after, before, "every sprite keeps its place");
        assert_eq!(atlas.next_shelf_y, footprint);
        assert_eq!((atlas.width(), atlas.height()), (64, 64));
        assert_eq!(atlas.take_upload(), AtlasUpload::Nothing);
        // And it still takes what fits where it had room.
        assert!(atlas.insert(4, 4, vec![0; 64]).is_some());
    }

    #[test]
    fn compact_is_noop_without_tombstones() {
        let mut atlas = SpriteAtlas::new();
        let pixels = vec![0u8; 8 * 8 * 4];
        let id = atlas.insert(8, 8, pixels.clone()).unwrap();
        let region_before = atlas.region(id).unwrap();
        // No tombstones → compaction does nothing (and must not corrupt state).
        assert_eq!(atlas.compact(), Compaction::Unchanged);
        assert_eq!(
            atlas.region(id).unwrap(),
            region_before,
            "compaction with no tombstones leaves regions untouched"
        );
    }

    #[test]
    fn build_pixel_buffer_skips_tombstones() {
        // A removed sprite must not bleed its stale pixels into the rebuilt
        // atlas texture: its old content area should be zeroed after re-upload.
        let mut atlas = SpriteAtlas::new();
        let red = [255u8, 0, 0, 255];
        let red_pixels: Vec<u8> = red.repeat(8 * 8);
        let id = atlas.insert(8, 8, red_pixels.clone()).unwrap();
        let region = atlas.region(id).unwrap();

        assert!(atlas.remove(id));
        let buf = atlas.build_pixel_buffer();
        let stride = (atlas.width() * 4) as usize;
        let read = |x: u32, y: u32| -> [u8; 4] {
            let off = (y as usize) * stride + (x as usize) * 4;
            [buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]
        };
        // The content area where red lived is now transparent (zeroed).
        assert_eq!(read(region.x, region.y), [0, 0, 0, 0]);
        assert_eq!(
            read(region.x + region.w - 1, region.y + region.h - 1),
            [0, 0, 0, 0]
        );
    }
}
