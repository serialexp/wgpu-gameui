//! A row of the settings view's page list: the page's glyph, its name and a
//! badge at the right (Forge `Nav`).

use crate::layout::Rect;
#[cfg(feature = "phosphor-icons")]
use crate::render::PhosphorIcon;
use crate::{DrawList, Ink, StyleKey, StyleResolver, TextBlock, TextSize};

/// Space inside a row: its 1px edge, then 7px.
const INSET: f32 = 8.0;
/// The glyph's column, and the gap after it and before a badge.
const GLYPH_W: f32 = 11.0;
const GAP: f32 = 7.0;
/// A text glyph's size, and a Phosphor glyph's (1.2em of it).
const GLYPH_SIZE: f32 = 10.0;
#[cfg(feature = "phosphor-icons")]
const ICON_SIZE: f32 = 12.0;
/// The carve under every line of a row (`--carve`): black at 50%, 1px up.
const CARVE_ALPHA: u8 = 128;

/// What a page's row in the page list shows at its right, in place of how
/// many of its settings differ from their default: "2 down", "1 problem".
/// From [`SettingsHooks::page_badge`](crate::SettingsHooks::page_badge).
#[derive(Clone, Debug, PartialEq)]
pub struct PageBadge {
    /// The badge's text; an empty one shows nothing.
    pub text: String,
    /// The ink it is drawn in.
    pub tone: PageBadgeTone,
}

impl PageBadge {
    /// A badge saying `text` in `tone`.
    pub fn new(text: impl Into<String>, tone: PageBadgeTone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

/// The ink of a [`PageBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageBadgeTone {
    /// Something to know, nothing wrong ([`Ink::Muted`]).
    #[default]
    Muted,
    /// Settings changed from their default ([`StyleKey::AccentDirty`]).
    Changed,
    /// Things a search found ([`StyleKey::AccentMatch`]).
    Match,
    /// Something that needs looking at ([`StyleKey::WarnSoftInk`]).
    Warn,
    /// Something wrong ([`StyleKey::DangerHint`]).
    Danger,
}

impl PageBadgeTone {
    fn ink(self, styles: &StyleResolver) -> [f32; 4] {
        match self {
            Self::Muted => styles.ink(Ink::Muted),
            Self::Changed => styles.color(StyleKey::AccentDirty),
            Self::Match => styles.color(StyleKey::AccentMatch),
            Self::Warn => styles.color(StyleKey::WarnSoftInk),
            Self::Danger => styles.color(StyleKey::DangerHint),
        }
    }
}

/// A row of the page list.
pub(super) struct NavRow<'a> {
    pub(super) tab: usize,
    pub(super) page: usize,
    pub(super) label: &'a str,
    pub(super) glyph: &'a str,
    /// What shows at the row's right: a search's count, the page's own
    /// badge, or how many of its settings changed.
    pub(super) badge: Option<PageBadge>,
}

/// Carve `block` into the surface.
pub(super) fn carved(block: TextBlock) -> TextBlock {
    block.with_shadow(0, 0, 0, CARVE_ALPHA, 0.0, -1.0, 0.0)
}

/// Draw `row` in `rect`. The open page's row is a raised face; a hovered
/// one is lit.
pub(super) fn draw_nav_row(
    row: &NavRow,
    rect: Rect,
    on: bool,
    hovered: bool,
    list: &mut DrawList,
    styles: &StyleResolver,
) {
    let radius = styles.scalar(StyleKey::BorderRadius);
    if on {
        list.chrome_rect_gradient(
            rect,
            radius,
            1.0,
            styles.color(StyleKey::NavActiveTop),
            styles.color(StyleKey::NavActiveBottom),
            styles.color(StyleKey::NavActiveEdge),
        );
        list.quad(
            rect.x + 1.0,
            rect.y + 1.0,
            (rect.width - 2.0).max(0.0),
            1.0,
            styles.color(StyleKey::NavActiveHighlight),
        );
    } else if hovered {
        list.rounded_rect(rect, radius, styles.color(StyleKey::RowHover));
    }

    let left = rect.x + INSET;
    let right = rect.right() - INSET;
    let mut label_x = left;
    if !row.glyph.is_empty() {
        draw_glyph(row.glyph, left, rect, on, list, styles);
        label_x += GLYPH_W + GAP;
    }

    let mut label_right = right;
    if let Some(badge) = row.badge.as_ref().filter(|badge| !badge.text.is_empty()) {
        let size = styles.text_size(TextSize::Caption);
        let font = styles.theme().mono_font.clone();
        let y = list.vcentered_text_y(rect.y, rect.height, size, font.as_ref(), &badge.text);
        let at = |x: f32| {
            carved(
                TextBlock::new(&badge.text, x, y)
                    .with_size(size)
                    .with_font_opt(font.clone())
                    .with_color_f32(badge.tone.ink(styles)),
            )
        };
        let width = list.measure_block(&at(0.0)).0;
        list.text(at(right - width));
        label_right = right - width - GAP;
    }

    let size = styles.text_size(TextSize::Row);
    let font = styles.theme().font.clone();
    let y = list.vcentered_text_y(rect.y, rect.height, size, font.as_ref(), row.label);
    list.text(carved(
        TextBlock::new(row.label, label_x, y)
            .with_size(size)
            .with_font_opt(font)
            .with_color_f32(styles.ink(if on { Ink::Max } else { Ink::Tab }))
            .with_max_width((label_right - label_x).max(1.0))
            .with_ellipsis(),
    ));
}

/// The page's glyph, centred in its column: a Phosphor icon by name, or the
/// text itself.
fn draw_glyph(
    glyph: &str,
    left: f32,
    rect: Rect,
    on: bool,
    list: &mut DrawList,
    styles: &StyleResolver,
) {
    let ink = styles.ink(if on { Ink::Icon } else { Ink::Caption });
    #[cfg(feature = "phosphor-icons")]
    if let Some(icon) = PhosphorIcon::from_name(glyph) {
        let at = Rect::new(
            left + (GLYPH_W - ICON_SIZE) / 2.0,
            rect.y + (rect.height - ICON_SIZE) / 2.0,
            ICON_SIZE,
            ICON_SIZE,
        );
        list.phosphor_icon(at, icon, ink);
        return;
    }
    let font = styles.theme().font.clone();
    let y = list.vcentered_text_y(rect.y, rect.height, GLYPH_SIZE, font.as_ref(), glyph);
    let at = |x: f32| {
        carved(
            TextBlock::new(glyph, x, y)
                .with_size(GLYPH_SIZE)
                .with_font_opt(font.clone())
                .with_color_f32(ink),
        )
    };
    let width = list.measure_block(&at(0.0)).0;
    list.text(at(left + (GLYPH_W - width) / 2.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;
    use crate::color::text_color;

    const RECT: Rect = Rect {
        x: 10.0,
        y: 20.0,
        width: 138.0,
        height: 22.0,
    };

    fn row<'a>(label: &'a str, glyph: &'a str, badge: Option<PageBadge>) -> NavRow<'a> {
        NavRow {
            tab: 0,
            page: 0,
            label,
            glyph,
            badge,
        }
    }

    fn drawn(row: &NavRow, on: bool, hovered: bool) -> DrawList {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        draw_nav_row(row, RECT, on, hovered, &mut list, &styles);
        list
    }

    fn text<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
        list.texts
            .iter()
            .find(|block| block.content == content)
            .unwrap_or_else(|| panic!("no {content:?} drawn"))
    }

    fn quads(list: &DrawList) -> Vec<([f32; 4], [f32; 4])> {
        list.chrome_instances()
            .map(|quad| (quad.rect, quad.bg))
            .collect()
    }

    #[test]
    fn the_open_row_is_a_raised_face_with_a_lit_top_edge() {
        let theme = Theme::forge();
        let list = drawn(&row("Servers", "", None), true, false);
        let face = list
            .chrome_instances()
            .find(|quad| quad.rect == [RECT.x, RECT.y, RECT.width, RECT.height])
            .expect("a face");
        assert_eq!(face.bg, theme.nav_active_top);
        assert_eq!(face.bg2, theme.nav_active_bottom);
        assert_eq!(face.border, theme.nav_active_edge);
        assert_eq!(face.widths, [1.0; 4]);
        assert!(
            quads(&list).contains(&(
                [RECT.x + 1.0, RECT.y + 1.0, RECT.width - 2.0, 1.0],
                theme.nav_active_highlight
            )),
            "{:?}",
            quads(&list)
        );
        let label = text(&list, "Servers");
        assert_eq!(
            label.color,
            text_color(StyleResolver::new(&theme).ink(Ink::Max))
        );
    }

    #[test]
    fn an_idle_row_has_no_face_and_a_hovered_one_is_lit() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let idle = drawn(&row("Rules", "", None), false, false);
        assert!(quads(&idle).is_empty(), "{:?}", quads(&idle));
        assert_eq!(text(&idle, "Rules").color, text_color(styles.ink(Ink::Tab)));
        let hovered = drawn(&row("Rules", "", None), false, true);
        assert!(
            quads(&hovered).iter().any(|(rect, bg)| *rect
                == [RECT.x, RECT.y, RECT.width, RECT.height]
                && *bg == theme.row_hover),
            "{:?}",
            quads(&hovered)
        );
    }

    #[test]
    fn every_line_is_carved() {
        let list = drawn(
            &row(
                "Rules",
                "◫",
                Some(PageBadge::new("2", PageBadgeTone::Changed)),
            ),
            false,
            false,
        );
        for content in ["Rules", "◫", "2"] {
            let shadow = text(&list, content).shadow.expect("a carve");
            assert_eq!(shadow.offset, [0.0, -1.0], "{content}");
            assert_eq!(shadow.color.a(), CARVE_ALPHA, "{content}");
        }
    }

    #[test]
    fn the_label_starts_after_the_glyph_column_or_at_the_inset() {
        let bare = drawn(&row("General", "", None), false, false);
        assert_eq!(text(&bare, "General").x, RECT.x + 8.0);
        let marked = drawn(&row("General", "◫", None), false, false);
        assert_eq!(text(&marked, "General").x, RECT.x + 8.0 + 11.0 + 7.0);
        let glyph = text(&marked, "◫");
        assert!(glyph.x >= RECT.x + 8.0 - 0.5 && glyph.x < RECT.x + 8.0 + 11.0);
        assert_eq!(glyph.font_size, 10.0);
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn a_phosphor_name_draws_its_icon_centred_in_the_glyph_column() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let list = drawn(&row("Servers", "plugs-connected", None), true, false);
        assert!(
            list.texts
                .iter()
                .all(|block| block.content != "plugs-connected"),
            "the name is not drawn as text"
        );
        let icon = list.icons_msdf.first().expect("an icon");
        assert_eq!(
            icon.local,
            Rect::new(
                RECT.x + 8.0 + (11.0 - 12.0) / 2.0,
                RECT.y + (22.0 - 12.0) / 2.0,
                12.0,
                12.0
            )
        );
        assert_eq!(icon.tint, styles.ink(Ink::Icon));
        let idle = drawn(&row("Servers", "plugs-connected", None), false, false);
        let icon = idle.icons_msdf.first().expect("an icon");
        assert_eq!(icon.tint, styles.ink(Ink::Caption));
    }

    #[test]
    fn a_badge_sits_at_the_right_in_its_tone_and_narrows_the_label() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        for (tone, ink) in [
            (PageBadgeTone::Muted, styles.ink(Ink::Muted)),
            (PageBadgeTone::Changed, theme.accent_dirty),
            (PageBadgeTone::Match, theme.accent_match),
            (PageBadgeTone::Warn, theme.warn_soft_ink),
            (PageBadgeTone::Danger, theme.danger_hint),
        ] {
            let label = "A page with rather a long name";
            let list = drawn(
                &row(label, "", Some(PageBadge::new("1 down", tone))),
                false,
                false,
            );
            let badge = text(&list, "1 down");
            assert_eq!(badge.color, text_color(ink), "{tone:?}");
            assert_eq!(badge.font_size, 9.0);
            let mut measure = DrawList::new();
            let width = measure.measure_block(badge).0;
            assert!((badge.x + width - (RECT.right() - 8.0)).abs() < 0.01);
            let name = text(&list, label);
            assert_eq!(name.max_width, badge.x - 7.0 - name.x);
        }
    }

    #[test]
    fn an_empty_badge_shows_nothing() {
        let list = drawn(
            &row("Rules", "", Some(PageBadge::new("", PageBadgeTone::Danger))),
            false,
            false,
        );
        assert_eq!(list.texts.len(), 1);
        assert_eq!(text(&list, "Rules").max_width, RECT.width - 16.0);
    }
}
