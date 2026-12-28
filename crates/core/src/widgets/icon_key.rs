//! Icon key — a square key holding one Phosphor icon or text glyph (Forge
//! `IconKey`).

use crate::Weight;
use crate::layout::Rect;
#[cfg(feature = "phosphor-icons")]
use crate::render::PhosphorIcon;
use crate::style::{Ink, StyleKey, StyleResolver};
use crate::text::TextBlock;

#[cfg(feature = "phosphor-icons")]
use super::Icon;
use super::material::Tone;
use super::{DrawContext, FocusId, PressState, Pressable, TooltipHint};

/// What a key's face shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyFace {
    /// A vector icon.
    #[cfg(feature = "phosphor-icons")]
    Icon(PhosphorIcon),
    /// A text glyph, as Forge's `IconKey glyph="■"` draws it: sans, weight
    /// 500, carved, at 12 / 11 / 10 px for the toolbar, status and header
    /// sizes.
    Glyph(&'static str),
}

/// The design's `--carve` text shadow: black at 50%, 1 px up.
const CARVE_ALPHA: u8 = 128;

/// A square key with a vector icon or a text glyph.
///
/// Icon key — a square key holding one Phosphor icon or text glyph (Forge
/// `IconKey`).
///
/// The design uses three sizes: [`IconKey::TOOLBAR`] (24), the theme's
/// [`IconKey::status_size`] ([`StyleKey::KeyStatusSize`]: 18 in Forge, status-bar
/// toggles) and its [`IconKey::header_size`] ([`StyleKey::KeyHeaderSize`]: 17
/// in Forge, dock and section headers, inline keys). The size is the face; the key's rect is one
/// [`StyleKey::Travel`] taller, because the face rests on its plinth and drops
/// by `travel` while pressed or [`held`](IconKey::held) — the icon rides down
/// with it.
///
/// Interaction, focus and the key material come from [`Pressable`]; this
/// widget adds the icon and the design's per-tone icon inks.
///
/// Icon faces ([`IconKey::new`]) need the `phosphor-icons` feature; glyph
/// faces ([`IconKey::glyph`]) are always available.
///
/// # Example
/// ```ignore
/// let header = IconKey::header_size(&styles);
/// let [w, h] = IconKey::new(PhosphorIcon::Plus, header).outer_size(&styles);
/// if IconKey::new(PhosphorIcon::Plus, header)
///     .tone(Tone::Ghost)
///     .draw(Rect::new(x, y, w, h), &mut ctx)
///     .clicked
/// {
///     new_session();
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct IconKey {
    face: KeyFace,
    size: f32,
    tone: Tone,
    held: bool,
    enabled: bool,
    focus_id: Option<FocusId>,
    travel: Option<f32>,
    radius: Option<f32>,
    hollow: bool,
}

impl IconKey {
    /// Toolbar key face size.
    pub const TOOLBAR: f32 = 24.0;
    /// Where the glyph and icon sizing steps from the header band to the
    /// status band (Forge's status key face).
    const STATUS_STEP: f32 = 18.0;

    /// The status-bar toggle face size, from the theme
    /// ([`StyleKey::KeyStatusSize`]).
    pub fn status_size(s: &StyleResolver) -> f32 {
        s.scalar(StyleKey::KeyStatusSize)
    }

    /// The dock / section header and inline key face size, from the theme
    /// ([`StyleKey::KeyHeaderSize`]).
    pub fn header_size(s: &StyleResolver) -> f32 {
        s.scalar(StyleKey::KeyHeaderSize)
    }

    /// A default-tone key showing `icon` on a `size` px square face.
    #[cfg(feature = "phosphor-icons")]
    pub fn new(icon: PhosphorIcon, size: f32) -> Self {
        Self::with_face(KeyFace::Icon(icon), size)
    }

    /// A default-tone key showing a text `glyph` (such as "■" or "›") on a
    /// `size` px square face, for the glyphs the icon set lacks.
    pub fn glyph(glyph: &'static str, size: f32) -> Self {
        Self::with_face(KeyFace::Glyph(glyph), size)
    }

    fn with_face(face: KeyFace, size: f32) -> Self {
        Self {
            face,
            size,
            tone: Tone::Default,
            held: false,
            enabled: true,
            focus_id: None,
            travel: None,
            radius: None,
            hollow: false,
        }
    }

    /// Wear another material [`Tone`] (ghost keys sit in headers and fields).
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Leave out the plinth under the face; see [`Pressable::hollow`].
    pub fn hollow(mut self, hollow: bool) -> Self {
        self.hollow = hollow;
        self
    }

    /// Keep the key down (a latched toggle); see [`Pressable::held`].
    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// Enable or disable the key (disabled keys fade and never click).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Join the Tab ring under `id`; Space/Enter activate the key while focused.
    pub fn focusable(mut self, id: FocusId) -> Self {
        self.focus_id = Some(id);
        self
    }

    /// Travel `travel` px instead of the theme's [`StyleKey::Travel`] (the
    /// design's small inline keys, such as a search field's clear key, travel
    /// 1).
    pub fn travel(mut self, travel: f32) -> Self {
        self.travel = Some(travel);
        self
    }

    /// Round the key's corners by `radius` px instead of the theme's
    /// [`StyleKey::BorderRadius`] (half the size gives a round key).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// The pressable the key is drawn with: interaction, focus and material.
    /// Its debug scope names the face (`IconKey FolderPlus`, `IconKey ■`),
    /// so a test can find one key among several.
    fn pressable(&self) -> Pressable {
        let name = match self.face {
            #[cfg(feature = "phosphor-icons")]
            KeyFace::Icon(icon) => format!("IconKey {icon:?}"),
            KeyFace::Glyph(glyph) => format!("IconKey {glyph}"),
        };
        let mut key = Pressable::new()
            .tone(self.tone)
            .held(self.held)
            .enabled(self.enabled)
            .hollow(self.hollow)
            .name(name);
        if let Some(id) = self.focus_id {
            key = key.focusable(id);
        }
        if let Some(travel) = self.travel {
            key = key.travel(travel);
        }
        if let Some(radius) = self.radius {
            key = key.radius(radius);
        }
        key
    }

    /// The rect size the key needs: its face plus the plinth travel beneath.
    pub fn outer_size(&self, s: &StyleResolver) -> [f32; 2] {
        [self.size, self.size + self.pressable().travel_px(s)]
    }

    /// Side of the square the icon is fitted into, for a face `face` px tall.
    /// Matches the design's glyph sizes at the three key sizes and scales past
    /// them.
    #[cfg(feature = "phosphor-icons")]
    fn icon_box(face: f32) -> f32 {
        if face >= Self::TOOLBAR {
            face * 11.0 / 24.0
        } else if face >= Self::STATUS_STEP {
            10.0
        } else {
            face * 9.0 / 17.0
        }
    }

    /// A text glyph's size on a face `face` px tall (Forge `IconKey`'s
    /// `fontSize`).
    fn glyph_size(face: f32) -> f32 {
        if face >= Self::TOOLBAR {
            12.0
        } else if face >= Self::STATUS_STEP {
            11.0
        } else {
            10.0
        }
    }

    /// The icon ink for this key's tone and state. A disabled key's ink needs
    /// no fade of its own; its [`Pressable`] fades the content.
    fn ink(&self, s: &StyleResolver, hovered: bool, pressed: bool) -> [f32; 4] {
        let down = pressed || self.held;
        match self.tone {
            Tone::Accent => s.color(StyleKey::OnAccent),
            Tone::Danger => s.color(StyleKey::OnDanger),
            Tone::Sunken => s.ink(Ink::Muted),
            Tone::Latch => super::material::latch_ink(s, hovered, down),
            Tone::Ghost if down => s.ink(Ink::Glyph),
            Tone::Ghost => s.ink(Ink::Cell),
            Tone::Default if self.held => s.ink(Ink::Max),
            Tone::Default if pressed => s.ink(Ink::Second),
            Tone::Default if hovered => s.ink(Ink::Max),
            Tone::Default => s.ink(Ink::Emph),
        }
    }

    /// Draw the key into `rect` (normally [`outer_size`](Self::outer_size))
    /// and return its interaction response; `clicked` includes keyboard
    /// activation while focused.
    pub fn draw(&self, rect: Rect, ctx: &mut DrawContext) -> crate::Response {
        self.pressable()
            .draw(rect, ctx, |key, ctx| self.draw_face(key.face, key, ctx))
    }

    /// [`draw`](Self::draw), with `hint` beside the key while the pointer is
    /// on it or it has the keyboard focus (the Forge `IconKey`'s `title`). A
    /// disabled key shows it too. The host paints it; see
    /// [`HintState`](super::HintState).
    pub fn draw_with_tooltip(
        &self,
        rect: Rect,
        hint: TooltipHint,
        ctx: &mut DrawContext,
    ) -> crate::Response {
        let response = self.draw(rect, ctx);
        ctx.tooltip(rect, self.focus_id, hint);
        response
    }

    /// Draw the icon or glyph centred on `face`, in the ink for `key`'s state.
    fn draw_face(&self, face: Rect, key: &PressState, ctx: &mut DrawContext) {
        let s = ctx.styles();
        let ink = self.ink(&s, key.hovered, key.pressed);
        match self.face {
            #[cfg(feature = "phosphor-icons")]
            KeyFace::Icon(icon) => {
                let side = Self::icon_box(face.height.min(face.width));
                let icon_rect = Rect::new(
                    face.x + (face.width - side) * 0.5,
                    face.y + (face.height - side) * 0.5,
                    side,
                    side,
                );
                Icon::new(icon).tint(ink).draw(icon_rect, ctx.draw_list);
            }
            KeyFace::Glyph(glyph) => {
                let size = Self::glyph_size(face.height.min(face.width));
                let font = s.theme().font.as_ref();
                let y = ctx
                    .draw_list
                    .vcentered_text_y(face.y, face.height, size, font, glyph);
                let mut block = TextBlock::new(glyph, 0.0, y)
                    .with_size(size)
                    .with_weight(Weight::MEDIUM)
                    .with_color_f32(ink)
                    .with_shadow(0, 0, 0, CARVE_ALPHA, 0.0, -1.0, 0.0)
                    .with_font_opt(font.cloned());
                // Measured at the weight it draws in.
                let (w, _) = ctx.draw_list.measure_block(&block);
                block.x = face.x + (face.width - w) * 0.5;
                ctx.draw_list.text(block);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DrawList, FocusState, InputState, Theme};

    fn input_at(x: f32, y: f32, down: bool, clicked: bool) -> InputState {
        InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_down: down,
            mouse_clicked: clicked,
            ..Default::default()
        }
    }

    /// Draw `key` at the origin in its outer size under `input`; returns the
    /// list and the response.
    fn draw(key: IconKey, input: &InputState) -> (DrawList, crate::Response) {
        let theme = Theme::forge();
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, input, 800.0, 600.0);
        let [w, h] = key.outer_size(&ctx.styles());
        let response = key.draw(Rect::new(0.0, 0.0, w, h), &mut ctx);
        (list, response)
    }

    fn away() -> InputState {
        input_at(500.0, 500.0, false, false)
    }

    #[test]
    fn outer_size_is_the_face_plus_travel() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let travel = theme.get(StyleKey::Travel).unwrap().as_scalar().unwrap();
        for size in [
            IconKey::header_size(&s),
            IconKey::status_size(&s),
            IconKey::TOOLBAR,
        ] {
            assert_eq!(
                IconKey::glyph("+", size).outer_size(&s),
                [size, size + travel]
            );
        }
    }

    #[test]
    fn the_header_and_status_sizes_follow_the_theme() {
        let forge = Theme::forge();
        let f = StyleResolver::new(&forge);
        assert_eq!(IconKey::header_size(&f), 17.0);
        assert_eq!(IconKey::status_size(&f), 18.0);
        let overlay = Theme::overlay();
        let o = StyleResolver::new(&overlay);
        assert_eq!(IconKey::header_size(&o), 28.0);
        assert_eq!(IconKey::status_size(&o), 28.0);
        assert_eq!(
            IconKey::glyph("+", IconKey::header_size(&o)).outer_size(&o)[0],
            28.0
        );
    }

    #[test]
    fn the_debug_scope_names_the_face() {
        let (list, _) = draw(IconKey::glyph("■", IconKey::TOOLBAR), &away());
        let names: Vec<&str> = list
            .debug_scopes()
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        assert!(names.contains(&"IconKey ■"), "{names:?}");
        #[cfg(feature = "phosphor-icons")]
        {
            let (list, _) = draw(
                IconKey::new(PhosphorIcon::FolderPlus, IconKey::TOOLBAR),
                &away(),
            );
            let names: Vec<&str> = list
                .debug_scopes()
                .iter()
                .map(|s| s.name.as_str())
                .collect();
            assert!(names.contains(&"IconKey FolderPlus"), "{names:?}");
        }
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn the_icon_sits_centred_on_the_face_at_the_design_size() {
        for (size, side) in [(17.0, 9.0), (18.0, 10.0), (24.0, 11.0)] {
            let (list, _) = draw(IconKey::new(PhosphorIcon::Plus, size), &away());
            assert_eq!(list.icons_msdf.len(), 1);
            let r = list.icons_msdf[0].local;
            assert!((r.width - side).abs() < 1e-4, "{size}: {r:?}");
            assert!(
                (r.x + r.width * 0.5 - size * 0.5).abs() < 1e-4,
                "{size}: {r:?}"
            );
            assert!(
                (r.y + r.height * 0.5 - size * 0.5).abs() < 1e-4,
                "{size}: {r:?}"
            );
        }
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn the_icon_drops_with_the_face_when_pressed_or_held() {
        let theme = Theme::forge();
        let travel = theme.get(StyleKey::Travel).unwrap().as_scalar().unwrap();
        let key = IconKey::new(PhosphorIcon::Plus, 17.0);
        let rest = draw(key, &away()).0.icons_msdf[0].local.y;
        let pressed = draw(key, &input_at(8.0, 8.0, true, false)).0.icons_msdf[0]
            .local
            .y;
        let held = draw(key.held(true), &away()).0.icons_msdf[0].local.y;
        assert_eq!(pressed - rest, travel);
        assert_eq!(held - rest, travel);
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn travel_and_radius_overrides_reach_the_key() {
        let key = IconKey::new(PhosphorIcon::X, 16.0).travel(1.0).radius(8.0);
        let theme = Theme::forge();
        assert_eq!(key.outer_size(&StyleResolver::new(&theme)), [16.0, 17.0]);
        let rest = draw(key, &away()).0.icons_msdf[0].local.y;
        let pressed = draw(key, &input_at(8.0, 8.0, true, false)).0.icons_msdf[0]
            .local
            .y;
        assert_eq!(pressed - rest, 1.0);
    }

    #[test]
    fn clicks_report_and_disabled_keys_ignore_them() {
        let click = input_at(8.0, 8.0, true, true);
        let key = IconKey::glyph("+", 17.0);
        assert!(draw(key, &click).1.clicked);
        assert!(!draw(key.enabled(false), &click).1.clicked);
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn icon_ink_follows_the_tone_and_state() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let tint = |key: IconKey, input: &InputState| draw(key, input).0.icons_msdf[0].tint;
        let hover = input_at(8.0, 8.0, false, false);
        let press = input_at(8.0, 8.0, true, false);
        let key = IconKey::new(PhosphorIcon::Plus, 17.0);

        assert_eq!(tint(key, &away()), s.ink(Ink::Emph));
        assert_eq!(tint(key, &hover), s.ink(Ink::Max));
        assert_eq!(tint(key, &press), s.ink(Ink::Second));
        assert_eq!(tint(key.held(true), &away()), s.ink(Ink::Max));

        let ghost = key.tone(Tone::Ghost);
        assert_eq!(tint(ghost, &away()), s.ink(Ink::Cell));
        assert_eq!(tint(ghost, &hover), s.ink(Ink::Cell));
        assert_eq!(tint(ghost, &press), s.ink(Ink::Glyph));

        assert_eq!(
            tint(key.tone(Tone::Accent), &away()),
            s.color(StyleKey::OnAccent)
        );
        // The pressable fades a disabled key's content, the icon included.
        let mut faded = s.ink(Ink::Emph);
        faded[3] *= crate::widgets::material::DISABLED_ALPHA;
        assert_eq!(tint(key.enabled(false), &hover), faded);
    }

    #[test]
    fn a_glyph_key_centres_its_glyph_at_the_design_size_and_ink() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        for (size, font) in [(15.0, 10.0), (17.0, 10.0), (18.0, 11.0), (24.0, 12.0)] {
            let key = IconKey::glyph("■", size).tone(Tone::Ghost);
            let (mut list, _) = draw(key, &away());
            #[cfg(feature = "phosphor-icons")]
            assert!(list.icons_msdf.is_empty());
            assert_eq!(list.texts.len(), 1, "{size}");
            let text = list.texts[0].clone();
            assert_eq!((text.content.as_str(), text.font_size), ("■", font));
            let cell = TextBlock::new("", 0.0, 0.0).with_color_f32(s.ink(Ink::Cell));
            assert_eq!(text.color, cell.color);
            let (w, _) = list.measure_block(&text);
            assert!(
                (text.x + w * 0.5 - size * 0.5).abs() < 0.01,
                "{size}: centred, not ellipsized"
            );
        }
    }

    #[test]
    fn a_glyph_drops_with_the_face_when_pressed() {
        let key = IconKey::glyph("›", 15.0).tone(Tone::Ghost).travel(1.0);
        let rest = draw(key, &away()).0.texts[0].y;
        let pressed = draw(key, &input_at(7.0, 7.0, true, false)).0.texts[0].y;
        assert_eq!(pressed - rest, 1.0);
    }
}
