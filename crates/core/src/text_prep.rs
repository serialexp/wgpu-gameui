//! The CPU half of drawing text and MSDF icons: placing every glyph into the
//! atlases, then building every unit's instances (one a quad, naming its
//! tile in texels). Nothing here needs a GPU, so a list's text can be
//! prepared, and its draw boxes taken, in a plain test. [`TextRenderer`]
//! mirrors the atlases to the GPU and uploads the instances kept in
//! [`MsdfPrepared`].
//!
//! A unit (`docs/design/draw-call-batching.md`, "New: units") is what draws
//! as one: a text command whose blocks have a shadow or glow draws all its
//! shadows, then all its glows, then all its fills, so it is one unit; without
//! those effects the sweeps reduce to one fill pass in block order, and each
//! block is a unit of its own.

use std::ops::Range;

use super::*;
use crate::render::Change;

/// The glyph and icon atlases as pixels, the font keys and the font system:
/// everything preparing a list's text needs, with no device.
pub(crate) struct MsdfCpu {
    pub(super) font_system: FontSystemHandle,
    pub(super) atlas: MsdfGlyphAtlas,
    #[cfg(feature = "phosphor-icons")]
    pub(super) icon_atlas: MsdfGlyphAtlas,
    /// Stable per-font keys for the atlas, assigned on first sighting. Decouples
    /// the atlas from cosmic-text's `fontdb::ID`.
    font_keys: HashMap<fontdb::ID, u64, rustc_hash::FxBuildHasher>,
    next_font_key: u64,
    /// The registered icon fonts' bytes, refreshed per list.
    #[cfg(feature = "phosphor-icons")]
    icon_fonts: Vec<&'static [u8]>,
    /// Whether the log already says that a frame needs more glyphs than an
    /// atlas holds.
    warned_full: bool,
}

/// How often one list may make room in an atlas and start over. The second
/// time drops every tile the frame doesn't use, so a third gains nothing.
const MAX_EVICTIONS: usize = 2;

/// How the tiles a prepared list draws were found in one atlas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tiles {
    /// The atlas's [`generation`](MsdfGlyphAtlas::generation) then.
    generation: u64,
    /// Whether a glyph didn't fit, though everything the frame doesn't use had
    /// gone: it is drawn with another size's tile, or not at all.
    missing: bool,
}

/// Blocks of text that draw together, and their instances.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextUnit {
    /// Into the list's text blocks.
    pub blocks: Range<u32>,
    /// Into [`MsdfPrepared::text_instances`].
    pub instances: Range<u32>,
}

/// What preparing a list's text did, counted for the last call to
/// [`MsdfCpu::prepare_texts`]. The work a frame-to-frame reuse would save
/// (`docs/design/frame-reuse.md`) is measured by these, not by the clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PrepareWork {
    /// Blocks with text, each looked up in the layout cache.
    pub(crate) blocks_looked_up: u32,
    /// Glyphs placed on the pixel grid.
    pub(crate) glyphs_placed: u32,
    /// Instances built for drawing, from every sweep.
    pub(crate) instances_built: u32,
}

/// A list's text and icons as prepared for drawing, kept until they are
/// uploaded. Reused from list to list: cleared, never freed.
#[derive(Default)]
pub(crate) struct MsdfPrepared {
    /// What the last [`MsdfCpu::prepare_texts`] did.
    pub(crate) work: PrepareWork,
    /// True when at least one glyph reused a cached fallback MSDF tile because
    /// the per-pass hinted upgrade budget was exhausted; tells `refresh_texts`
    /// to keep preparing on subsequent frames until all upgrades complete.
    pub(crate) hint_upgrades_pending: bool,
    /// The glyph atlas's tiles as the text was prepared.
    text_tiles: Tiles,
    /// The icon atlas's tiles as the icons were prepared.
    #[cfg(feature = "phosphor-icons")]
    icon_tiles: Tiles,
    placements: Vec<GlyphPlacement>,
    /// The conversions the last quad needed, for the next.
    memo: QuadMemo,
    /// What each text block's glyphs share.
    block_effects: Vec<BlockEffects>,
    /// Each text block's glyphs in `placements`.
    block_glyphs: Vec<Range<u32>>,
    /// Every text unit's instances, one unit after another.
    pub(crate) text_instances: Vec<MsdfInstance>,
    /// Each text block's instances from its shadow, glow and fill sweeps, in
    /// `text_instances`; empty where a sweep drew nothing.
    pub(crate) block_sweeps: Vec<[Range<u32>; 3]>,
    /// The text units, in paint order.
    pub(crate) text_units: Vec<TextUnit>,
    /// Each text command's instances, in paint order: its units, one after
    /// another.
    pub(crate) text_commands: Vec<Range<u32>>,
    /// A block's glyphs and instances built again by
    /// [`MsdfCpu::refresh_texts`], before they replace the ones it had.
    refreshed_placements: Vec<GlyphPlacement>,
    refreshed_instances: Vec<MsdfInstance>,
    /// Every drawn icon's instance, in icon order.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) icon_instances: Vec<MsdfInstance>,
    /// Icon `i`'s instance is `icon_starts[i]..icon_starts[i + 1]`; none for
    /// an icon that doesn't draw.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) icon_starts: Vec<u32>,
}

impl MsdfPrepared {
    /// Where the tiles of the glyphs and icons are, to compare with what a later
    /// list prepared here finds: while it is the same, a glyph drawn the same
    /// has the same instance. `None` when a glyph didn't fit, so the next list
    /// may draw more than this one.
    pub(crate) fn tiles(&self) -> Option<[u64; 2]> {
        #[cfg(feature = "phosphor-icons")]
        let icons = self.icon_tiles;
        #[cfg(not(feature = "phosphor-icons"))]
        let icons = Tiles::default();
        (!self.text_tiles.missing && !icons.missing)
            .then_some([self.text_tiles.generation, icons.generation])
    }

    /// Block `block`'s instances from each of its sweeps.
    pub(crate) fn block_instances(&self, block: usize) -> impl Iterator<Item = &[MsdfInstance]> {
        self.block_sweeps[block]
            .iter()
            .map(|range| &self.text_instances[range.start as usize..range.end as usize])
    }

    /// How many glyphs block `block` placed (read by the icon tests).
    #[cfg(all(test, feature = "phosphor-icons"))]
    pub(crate) fn block_glyphs_len(&self, block: usize) -> usize {
        self.block_glyphs[block].len()
    }

    /// The instances of icons `icons`.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn icon_range(&self, icons: Range<u32>) -> Range<u32> {
        self.icon_starts[icons.start as usize]..self.icon_starts[icons.end as usize]
    }
}

/// The box a glyph of `block` has to reach into to show: its clip, widened
/// by how far a glyph draws past its line box and cell (ink above the line or
/// left of the pen, an italic's overhang) and by the block's effects. The clip
/// is cut to the target's `view` (`[left, top, right, bottom]`) when that is
/// known, since nothing outside it shows either. `None` for a block with
/// neither, all of which can show.
pub(super) fn cull_bounds(block: &TextBlock, view: Option<[f32; 4]>) -> Option<[f32; 4]> {
    let clip = block
        .clip
        .map(|c| [c.x, c.y, c.x + c.width, c.y + c.height]);
    let [left, top, right, bottom] = match (clip, view) {
        (Some(c), Some(v)) => [
            c[0].max(v[0]),
            c[1].max(v[1]),
            c[2].min(v[2]),
            c[3].min(v[3]),
        ],
        (Some(b), None) | (None, Some(b)) => b,
        (None, None) => return None,
    };
    let mut reach = block.font_size.max(block.line_height);
    if let Some(outline) = &block.outline {
        reach += outline.width_px;
    }
    if let Some(shadow) = &block.shadow {
        reach += shadow.offset[0].abs().max(shadow.offset[1].abs()) + shadow.softness;
    }
    if let Some(glow) = &block.glow {
        reach += glow.radius_px;
    }
    Some([left - reach, top - reach, right + reach, bottom + reach])
}

/// The glyphs of `layout` on the lines whose box meets `bounds`
/// ([`cull_bounds`]). Lines run top to bottom, so the first and last are
/// found by search, and a long text clipped to a screenful places a
/// screenful. All of them without bounds, and for vertical text, whose
/// lines are its stacked clusters rather than rows.
pub(super) fn glyphs_in_clip(
    block: &TextBlock,
    layout: &crate::shaping::ShapedLayout,
    bounds: Option<[f32; 4]>,
) -> Range<usize> {
    let all = 0..layout.glyphs.len();
    let Some([_, top, _, bottom]) = bounds else {
        return all;
    };
    if block.vertical || layout.lines.is_empty() {
        return all;
    }
    let lines = &layout.lines;
    let first = lines.partition_point(|line| block.y + line.top + line.height < top);
    let end = lines.partition_point(|line| block.y + line.top <= bottom);
    if first >= end {
        return 0..0;
    }
    lines[first].glyphs.start as usize..lines[end - 1].glyphs.end as usize
}

impl MsdfCpu {
    /// The font system's generation (see `SharedFontSystem::generation`).
    pub(super) fn font_generation(&self) -> u64 {
        self.font_system
            .lock()
            .expect("FontSystem poisoned")
            .generation()
    }

    pub(crate) fn new(font_system: FontSystemHandle) -> Self {
        Self {
            font_system,
            atlas: MsdfGlyphAtlas::new(),
            // Icons use the same MSDF machinery, generated at a higher
            // reference size (they render anywhere from ~16px steppers to
            // ~48px gallery cells) and the standard distance ramp, so the
            // shared shader's AA math is unchanged.
            #[cfg(feature = "phosphor-icons")]
            icon_atlas: MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE),
            font_keys: HashMap::default(),
            next_font_key: 0,
            #[cfg(feature = "phosphor-icons")]
            icon_fonts: Vec::new(),
            warned_full: false,
        }
    }

    /// Start a frame: the tiles it uses stay in the atlases until the next.
    pub(super) fn begin_frame(&mut self) {
        self.atlas.begin_frame();
        #[cfg(feature = "phosphor-icons")]
        self.icon_atlas.begin_frame();
    }

    /// Say once that a frame's glyphs don't fit an atlas.
    fn warn_full(&mut self) {
        if !std::mem::replace(&mut self.warned_full, true) {
            log::warn!(
                "wgpu-gameui: one frame draws more distinct glyphs than the glyph atlas holds at its largest; some are drawn with another size's tile, or not at all."
            );
        }
    }

    pub(super) fn font_key(&mut self, id: fontdb::ID) -> u64 {
        resolve_font_key(&mut self.font_keys, &mut self.next_font_key, id)
    }

    /// Prepare `texts` for drawing as `commands` (each a range of blocks drawn
    /// as one paint command), placed on `grid`. Every glyph goes into the
    /// atlas before any quad is built, so the atlas the list's draws sample
    /// holds all of them. Growing it moves no tile, and a quad names its tile
    /// in texels, so no quad depends on how big the atlas ended up. Making room
    /// in a full one does move them, so every block is then placed again.
    pub(crate) fn prepare_texts(
        &mut self,
        out: &mut MsdfPrepared,
        grid: PixelGrid,
        texts: &[TextBlock],
        commands: impl IntoIterator<Item = Range<u32>>,
    ) {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_shape").entered();

        out.block_effects.clear();
        out.block_effects.extend(texts.iter().map(BlockEffects::of));
        out.text_instances.clear();
        out.block_sweeps.clear();
        out.text_units.clear();
        out.text_commands.clear();
        out.work = PrepareWork::default();

        // Place every block. The layouts come from the font system shared with
        // the measurers, which shapes through cosmic-text only for a layout it
        // doesn't keep — so a block measured for layout earlier this frame, or
        // drawn on an earlier one, is not shaped again.
        //
        // The font system stays locked for the whole pass, including drawing
        // new glyphs into the atlas (~1.5 ms each, once per glyph): a placed
        // glyph borrows its layout from the shared cache, and its outline
        // comes from the font system. Measuring and drawing run on one thread,
        // so nothing waits on it; a renderer on another thread sharing this
        // handle would wait for the pass.
        let fs_handle = Arc::clone(&self.font_system);
        let mut shared = fs_handle.lock().expect("FontSystem poisoned");
        let mut evictions = 0;
        let missing = loop {
            out.placements.clear();
            out.block_glyphs.clear();
            out.hint_upgrades_pending = false;
            let mut hint_upgrade_budget = HINT_UPGRADE_BUDGET_PER_PASS;
            self.atlas.take_overflow();
            for block in texts {
                let start = out.placements.len() as u32;
                if !block.content.is_empty() {
                    out.work.blocks_looked_up += 1;
                    let (layout, fs) = shared.resolve(
                        &LayoutSpec::of_block(block),
                        &block.content,
                        block.prepared.as_ref(),
                    );
                    let bounds = cull_bounds(block, grid.viewport());
                    append_placements(
                        &mut self.atlas,
                        &mut self.font_keys,
                        &mut self.next_font_key,
                        fs,
                        block,
                        &block.spans,
                        &layout.glyphs[glyphs_in_clip(block, layout, bounds)],
                        bounds,
                        grid,
                        &mut hint_upgrade_budget,
                        &mut out.hint_upgrades_pending,
                        &mut out.placements,
                    );
                }
                out.block_glyphs.push(start..out.placements.len() as u32);
            }
            // A glyph that didn't fit: make room, and place every block again,
            // since the tiles of the ones already placed have moved.
            if !self.atlas.take_overflow() {
                break false;
            }
            if evictions == MAX_EVICTIONS || !self.atlas.evict_stale() {
                break true;
            }
            evictions += 1;
        };
        drop(shared);
        if missing {
            self.warn_full();
        }
        out.text_tiles = Tiles {
            generation: self.atlas.generation(),
            missing,
        };

        // Every unit's instances.
        let sweep = Sweep {
            px_range: self.atlas.px_range(),
        };
        out.block_sweeps.resize(texts.len(), [0..0, 0..0, 0..0]);
        for blocks in commands {
            let start = out.text_instances.len() as u32;
            let effects = texts[blocks.start as usize..blocks.end as usize]
                .iter()
                .any(|b| b.shadow.is_some() || b.glow.is_some());
            if effects {
                out.build_unit(&sweep, blocks);
            } else {
                for block in blocks {
                    out.build_fill_unit(&sweep, block);
                }
            }
            out.text_commands
                .push(start..out.text_instances.len() as u32);
        }
        out.work.glyphs_placed = out.placements.len() as u32;
        out.work.instances_built = out.text_instances.len() as u32;
    }

    /// Bring `out` up to date with `texts` without preparing them from
    /// nothing. `out` holds the text last prepared in this list's place, and
    /// `texts` keeps every record's place against that list (the renderer's
    /// frame comparison found none that moved): the same grid and fonts, the same paint commands, and blocks that lay out, cull and
    /// draw as they did. `changes` says how each block differs from the one
    /// prepared.
    ///
    /// A block that is the same is left as it is, its glyphs, units and
    /// instances included. A block that only looks different (a colour) has
    /// its glyphs placed and its instances built again, into the ranges they
    /// had, so units and commands stay as they were.
    ///
    /// `false`, with `out` partly written, when that does not hold: a block
    /// changed place, or placed or built a different number of glyphs or
    /// instances than it had, or the atlas moved its tiles or is full. The caller then prepares the list from nothing.
    pub(crate) fn refresh_texts(
        &mut self,
        out: &mut MsdfPrepared,
        grid: PixelGrid,
        texts: &[TextBlock],
        changes: &[Change],
    ) -> bool {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_refresh").entered();

        out.work = PrepareWork::default();
        let tiles = Tiles {
            generation: self.atlas.generation(),
            missing: false,
        };
        if out.hint_upgrades_pending
            || out.text_tiles != tiles
            || out.block_glyphs.len() != texts.len()
            || changes.len() != texts.len()
        {
            return false;
        }
        let mut hint_upgrade_budget = HINT_UPGRADE_BUDGET_PER_PASS;
        let sweep = Sweep {
            px_range: self.atlas.px_range(),
        };
        self.atlas.take_overflow();
        // Locked only when a block has to be placed again.
        let fs_handle = Arc::clone(&self.font_system);
        let mut shared = None;
        for (b, (block, change)) in texts.iter().zip(changes).enumerate() {
            match change {
                Change::Same => continue,
                Change::Look => {}
                Change::Place => return false,
            }
            let glyphs = out.block_glyphs[b].clone();
            let glyphs = glyphs.start as usize..glyphs.end as usize;
            out.refreshed_placements.clear();
            if !block.content.is_empty() {
                out.work.blocks_looked_up += 1;
                let shared =
                    shared.get_or_insert_with(|| fs_handle.lock().expect("FontSystem poisoned"));
                let (layout, fs) = shared.resolve(
                    &LayoutSpec::of_block(block),
                    &block.content,
                    block.prepared.as_ref(),
                );
                let bounds = cull_bounds(block, grid.viewport());
                append_placements(
                    &mut self.atlas,
                    &mut self.font_keys,
                    &mut self.next_font_key,
                    fs,
                    block,
                    &block.spans,
                    &layout.glyphs[glyphs_in_clip(block, layout, bounds)],
                    bounds,
                    grid,
                    &mut hint_upgrade_budget,
                    &mut out.hint_upgrades_pending,
                    &mut out.refreshed_placements,
                );
            }
            if self.atlas.take_overflow() || out.refreshed_placements.len() != glyphs.len() {
                return false;
            }
            out.placements[glyphs.clone()].copy_from_slice(&out.refreshed_placements);
            out.work.glyphs_placed += glyphs.len() as u32;
            out.block_effects[b] = BlockEffects::of(block);
            for kind in 0..3 {
                let range = out.block_sweeps[b][kind].clone();
                out.refreshed_instances.clear();
                for p in &out.placements[glyphs.clone()] {
                    push_sweep_quad(
                        &mut out.refreshed_instances,
                        &mut out.memo,
                        &sweep,
                        p,
                        &out.block_effects[b],
                        kind,
                    );
                }
                if out.refreshed_instances.len() != range.len() {
                    return false;
                }
                out.text_instances[range.start as usize..range.end as usize]
                    .copy_from_slice(&out.refreshed_instances);
                out.work.instances_built += range.len() as u32;
            }
        }
        true
    }

    /// Prepare `icons` for drawing. Like text, every icon's glyph goes into the
    /// icon atlas before any quad is built.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn prepare_icons(&mut self, out: &mut MsdfPrepared, icons: &[IconMsdf]) {
        out.icon_instances.clear();
        out.icon_starts.clear();
        // One lock acquisition for the whole list; the bytes are `'static`, so
        // MSDF generation below runs with the registry unlocked.
        icon_font_snapshot(&mut self.icon_fonts);
        let mut evictions = 0;
        let missing = loop {
            self.icon_atlas.take_overflow();
            for icon in icons {
                // An icon from an unregistered font simply doesn't draw.
                if let Some(data) = self.icon_fonts.get(icon.glyph.font.index() as usize) {
                    self.icon_atlas.glyph(
                        icon.glyph.font.index() as u64,
                        icon.glyph.glyph_id,
                        GlyphSizing::Scalable,
                        data,
                    );
                }
            }
            if !self.icon_atlas.take_overflow() {
                break false;
            }
            if evictions == MAX_EVICTIONS || !self.icon_atlas.evict_stale() {
                break true;
            }
            evictions += 1;
        };
        if missing {
            self.warn_full();
        }
        out.icon_tiles = Tiles {
            generation: self.icon_atlas.generation(),
            missing,
        };
        let px_range = self.icon_atlas.px_range();
        for icon in icons {
            out.icon_starts.push(out.icon_instances.len() as u32);
            let tile = self.icon_atlas.cached(
                icon.glyph.font.index() as u64,
                icon.glyph.glyph_id,
                GlyphSizing::Scalable,
            );
            if let Some(Some(tile)) = tile {
                push_icon_quad(&mut out.icon_instances, &tile, icon, px_range);
            }
        }
        out.icon_starts.push(out.icon_instances.len() as u32);
    }
}

/// What every glyph quad of one list is built against.
struct Sweep {
    px_range: f32,
}

impl MsdfPrepared {
    /// Build the unit of blocks `blocks`: every shadow, then every glow, then
    /// every fill (and outline), so each glyph's shadow and glow sit behind
    /// all the unit's fills.
    fn build_unit(&mut self, sweep: &Sweep, blocks: Range<u32>) {
        let start = self.text_instances.len() as u32;
        for kind in 0..3 {
            for block in blocks.clone() {
                let from = self.text_instances.len() as u32;
                let glyphs = self.block_glyphs[block as usize].clone();
                let effects = &self.block_effects[block as usize];
                for p in &self.placements[glyphs.start as usize..glyphs.end as usize] {
                    push_sweep_quad(
                        &mut self.text_instances,
                        &mut self.memo,
                        sweep,
                        p,
                        effects,
                        kind,
                    );
                }
                self.block_sweeps[block as usize][kind] = from..self.text_instances.len() as u32;
            }
        }
        self.text_units.push(TextUnit {
            blocks,
            instances: start..self.text_instances.len() as u32,
        });
    }
}

impl MsdfPrepared {
    /// [`build_unit`](Self::build_unit) for one block that has no shadow and
    /// no glow (the caller has checked): only the fill sweep has anything to
    /// emit, so the other two are not walked. The recorded sweeps are what
    /// `build_unit` records for such a block: empty shadow and glow ranges at
    /// the block's start, then the fills.
    fn build_fill_unit(&mut self, sweep: &Sweep, block: u32) {
        let from = self.text_instances.len() as u32;
        let glyphs = self.block_glyphs[block as usize].clone();
        let effects = &self.block_effects[block as usize];
        for p in &self.placements[glyphs.start as usize..glyphs.end as usize] {
            push_sweep_quad(
                &mut self.text_instances,
                &mut self.memo,
                sweep,
                p,
                effects,
                2,
            );
        }
        let end = self.text_instances.len() as u32;
        self.block_sweeps[block as usize] = [from..from, from..from, from..end];
        self.text_units.push(TextUnit {
            blocks: block..block + 1,
            instances: from..end,
        });
    }
}

/// One glyph's quad for sweep `kind`: 0 its shadow, 1 its glow, 2 its fill
/// and outline. Nothing for a shadow or glow the glyph doesn't have.
fn push_sweep_quad(
    out: &mut Vec<MsdfInstance>,
    memo: &mut QuadMemo,
    sweep: &Sweep,
    p: &GlyphPlacement,
    effects: &BlockEffects,
    kind: usize,
) {
    let px_range = sweep.px_range;
    // Effects are capped to the field's reach, so they follow the glyph
    // instead of filling its tile.
    let safe = field_reach(p.font_size, px_range, p.tile.ref_px);
    let style = match kind {
        0 => {
            let Some((color, offset, softness)) = effects.shadow else {
                return;
            };
            // A shadow is a fill with widened AA.
            QuadStyle {
                fill: color,
                outline: [0.0; 4],
                outline_width: 0.0,
                softness: softness.min(safe),
                offset,
            }
        }
        1 => {
            let Some((color, radius)) = effects.glow else {
                return;
            };
            // The glow is a grown, soft, fill-less halo; its band (width +
            // softness) stays within the field's reach (graceful degradation
            // at small sizes).
            let radius = radius.min(safe / 1.5);
            let softness = (radius * 0.5).max(0.5).min((safe - radius).max(0.0));
            QuadStyle {
                fill: [0.0; 4],
                outline: color,
                outline_width: radius,
                softness,
                offset: [0.0, 0.0],
            }
        }
        _ => {
            let (outline, outline_width) = effects.outline.unwrap_or(([0.0; 4], 0.0));
            QuadStyle {
                fill: p.fill,
                outline,
                outline_width: outline_width.min(safe),
                softness: 0.0,
                offset: [0.0, 0.0],
            }
        }
    };
    push_glyph_quad(out, p, effects.clip, px_range, &style, memo);
}

#[cfg(all(test, feature = "bundled-font"))]
#[path = "text_prep_tests.rs"]
mod tests;
