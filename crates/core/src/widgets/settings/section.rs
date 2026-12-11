//! A section's title strip; see [`SettingSection`].

use super::view::description;
use crate::layout::Rect;
use crate::{
    Button, DrawList, FocusId, Ink, StyleKey, StyleResolver, TextSize, Tone, Tracking, UiContext,
};

/// The space above the strip.
const MARGIN_TOP: f32 = 10.0;
/// The strip itself.
const STRIP_H: f32 = 28.0;
/// The gap between the title, its count and the action.
const GAP: f32 = 8.0;
/// The space above and below the sentence under the strip.
const DESCRIPTION_PAD_TOP: f32 = 7.0;
const DESCRIPTION_PAD_BOTTOM: f32 = 4.0;
/// The action key: its face's height, its caption's size and the space
/// either side of it.
pub(super) const ACTION_FACE_H: f32 = 18.0;
const ACTION_FONT: f32 = 10.5;
const ACTION_PAD_X: f32 = 8.0;
/// What sits between a search crumb's tab and page.
const CRUMB_SEPARATOR: &str = " \u{203a} ";

/// A section of a settings page: its title in small mono capitals on a strip
/// with a carved edge, an optional count after it, an optional key at the
/// right ("Add Server"), and an optional sentence under it.
///
/// The settings view draws one for each titled [`SettingsSection`](super::SettingsSection);
/// a custom page draws its own with it, so the two look alike:
///
/// ```ignore
/// let section = SettingSection::new("Notification servers")
///     .count(servers.len())
///     .action("Add Server", add_id);
/// // When planning the row:
/// let height = section.height(layout.right - layout.left, list, layout.styles);
/// // When drawing it:
/// if section.draw((frame.left, frame.right), row.top, frame.styles, ui) {
///     add_server();
/// }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SettingSection<'a> {
    title: &'a str,
    crumb: Option<&'a str>,
    count: Option<usize>,
    description: Option<&'a str>,
    action: Option<(&'a str, FocusId)>,
}

impl<'a> SettingSection<'a> {
    /// A section titled `title`.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            ..Self::default()
        }
    }

    /// Show `count` after the title: how many rows the section holds.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Put `text` under the strip. An empty sentence shows nothing.
    pub fn describe(mut self, text: &'a str) -> Self {
        self.description = (!text.is_empty()).then_some(text);
        self
    }

    /// Put a small key captioned `caption` at the strip's right, which joins
    /// the keyboard ring as `id`. [`draw`](Self::draw) reports its press.
    pub fn action(mut self, caption: &'a str, id: FocusId) -> Self {
        self.action = Some((caption, id));
        self
    }

    /// A search's crumb: `page` after the title, which names the tab.
    pub(super) fn crumb(mut self, page: &'a str) -> Self {
        self.crumb = Some(page);
        self
    }

    /// How tall the section's head is at `width`: the space above the strip,
    /// the strip, and the sentence under it.
    pub fn height(&self, width: f32, list: &mut DrawList, styles: &StyleResolver) -> f32 {
        MARGIN_TOP + STRIP_H + self.description_height(width, list, styles)
    }

    fn description_height(&self, width: f32, list: &mut DrawList, styles: &StyleResolver) -> f32 {
        match self.description {
            Some(text) => {
                let block = description(styles, text, width, 0.0, 0.0);
                DESCRIPTION_PAD_TOP + list.measure_block(&block).1 + DESCRIPTION_PAD_BOTTOM
            }
            None => 0.0,
        }
    }

    /// Where the action key sits when the head is drawn from `top` between
    /// `left` and `right`; `None` without one.
    pub fn action_rect(
        &self,
        (left, right): (f32, f32),
        top: f32,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> Option<Rect> {
        let (caption, _) = self.action?;
        let (width, height) = action_key_size(caption, list, styles);
        let strip = top + MARGIN_TOP;
        Some(Rect::new(
            (right - width).max(left),
            strip + (STRIP_H - height) / 2.0,
            width,
            height,
        ))
    }

    /// Draw the head from `top` between `left` and `right`. Returns whether
    /// the action key was pressed.
    pub fn draw(
        &self,
        (left, right): (f32, f32),
        top: f32,
        styles: &StyleResolver,
        ui: &mut UiContext,
    ) -> bool {
        let strip = top + MARGIN_TOP;
        let key = self.action_rect((left, right), top, ui.list(), styles);
        let list = ui.list();
        // The carved edge: a dark rule along the strip's foot, a faint light
        // line under it.
        let width = (right - left).max(0.0);
        let foot = strip + STRIP_H;
        list.quad(
            left,
            foot - 1.0,
            width,
            1.0,
            styles.color(StyleKey::SectionRule),
        );
        list.quad(
            left,
            foot,
            width,
            1.0,
            styles.color(StyleKey::SectionHighlight),
        );

        let caps = |text: &str, x: f32, ink: Ink| {
            styles.caption_block(text, x, 0.0, Tracking::Section, ink)
        };
        let font = styles.theme().mono_font.clone();
        let size = styles.text_size(TextSize::Caption);
        let y = list.vcentered_text_y(strip, STRIP_H, size, font.as_ref(), "A");
        // The title and its count share what the key leaves.
        let end = key.map_or(right, |key| key.x - GAP);
        let count = self.count.map(|count| count.to_string());
        let count_w = count.as_deref().map_or(0.0, |count| {
            list.measure_block(&caps(count, 0.0, Ink::Caption)).0 + GAP
        });
        let mut x = left;
        let mut parts = vec![(self.title, Ink::Glyph)];
        if let Some(page) = self.crumb {
            parts.push((CRUMB_SEPARATOR, Ink::Dim));
            parts.push((page, Ink::Glyph));
        }
        for (text, ink) in parts {
            let room = (end - count_w - x).max(0.0);
            let mut block = caps(text, x, ink).with_max_width(room).with_ellipsis();
            block.y = y;
            x += list.measure_block(&block).0.min(room);
            list.text(block);
        }
        if let Some(count) = count.as_deref() {
            let mut block = caps(count, x + GAP, Ink::Caption);
            block.y = y;
            list.text(block);
        }
        if let Some(text) = self.description {
            list.text(
                description(styles, text, width, left, foot + DESCRIPTION_PAD_TOP)
                    .with_color_f32(styles.ink(Ink::Muted)),
            );
        }

        let (Some((caption, id)), Some(key)) = (self.action, key) else {
            return false;
        };
        ui.push();
        ui.translate(key.x, key.y);
        let pressed = ui.button(
            action_key(caption).focusable(id),
            Some(key.width),
            Some(key.height),
        );
        ui.pop();
        pressed
    }
}

/// The design's small ghost key for a section's action, and a list
/// editor's Remove.
pub(super) fn action_key(caption: &str) -> Button {
    Button::new(caption)
        .tone(Tone::Ghost)
        .font_size(ACTION_FONT)
        .pad_x(ACTION_PAD_X)
}

/// How wide and tall [`action_key`] is with `caption`: its face, and the
/// travel under it.
pub(super) fn action_key_size(
    caption: &str,
    list: &mut DrawList,
    styles: &StyleResolver,
) -> (f32, f32) {
    let width = action_key(caption).intrinsic_size(list, styles).0;
    (width, ACTION_FACE_H + styles.scalar(StyleKey::Travel))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputState, TextBlock, Theme, UiState};

    const EDGES: (f32, f32) = (20.0, 420.0);
    const TOP: f32 = 50.0;
    const ADD: FocusId = 0xADD;

    /// Draw `section` for one frame with `input`, returning what it drew and
    /// whether its key was pressed.
    fn frame(
        section: &SettingSection,
        ui_state: &mut UiState,
        mut input: InputState,
    ) -> (DrawList, bool) {
        let theme = Theme::forge();
        ui_state.begin_frame(&mut input, &theme, 1.0 / 60.0, &|_: &mut InputState| {});
        let mut list = DrawList::new();
        let styles = StyleResolver::new(&theme);
        let pressed = {
            let mut ui = UiContext::interactive(&mut list, &input, ui_state, &theme);
            section.draw(EDGES, TOP, &styles, &mut ui)
        };
        ui_state.end_frame(&[]);
        (list, pressed)
    }

    fn drawn(section: &SettingSection) -> DrawList {
        frame(section, &mut UiState::new(), InputState::default()).0
    }

    fn text<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
        list.texts
            .iter()
            .find(|block| block.content == content)
            .unwrap_or_else(|| panic!("no {content:?} drawn"))
    }

    #[test]
    fn the_head_is_the_margin_and_the_strip() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        let section = SettingSection::new("Rules").count(3);
        assert_eq!(section.height(400.0, &mut list, &styles), 38.0);
    }

    #[test]
    fn a_description_sits_under_the_strip_in_muted_ink() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        let sentence = "Pushed by the Work server. Change them in the server's config.";
        let section = SettingSection::new("Calendar feeds").describe(sentence);
        let lines = list
            .measure_block(&description(&styles, sentence, 400.0, 0.0, 0.0))
            .1;
        assert_eq!(
            section.height(400.0, &mut list, &styles),
            38.0 + 7.0 + lines + 4.0
        );
        let list = drawn(&section);
        let block = text(&list, sentence);
        assert_eq!(block.y, TOP + 38.0 + 7.0);
        assert_eq!(block.font_size, 10.5);
        assert_eq!(
            block.color,
            crate::color::text_color(styles.ink(Ink::Muted))
        );
        // An empty sentence is none at all.
        let none = SettingSection::new("Feeds").describe("");
        assert_eq!(none.height(400.0, &mut DrawList::new(), &styles), 38.0);
    }

    #[test]
    fn the_title_is_glyph_capitals_and_the_count_follows_in_caption_ink() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let list = drawn(&SettingSection::new("Notification servers").count(2));
        let title = text(&list, "NOTIFICATION SERVERS");
        assert_eq!(title.x, EDGES.0);
        assert_eq!(title.font_size, 9.0);
        assert_eq!(
            title.letter_spacing,
            9.0 * styles.scalar(StyleKey::Tracking(Tracking::Section))
        );
        assert_eq!(
            title.color,
            crate::color::text_color(styles.ink(Ink::Glyph))
        );
        let count = text(&list, "2");
        assert_eq!(
            count.color,
            crate::color::text_color(styles.ink(Ink::Caption))
        );
        assert!(count.x > title.x + GAP, "{} after {}", count.x, title.x);
        assert_eq!(count.y, title.y);
    }

    #[test]
    fn the_strip_has_a_carved_edge() {
        let theme = Theme::forge();
        let list = drawn(&SettingSection::new("Rules"));
        let foot = TOP + 38.0;
        let rules: Vec<_> = list
            .chrome_instances()
            .map(|quad| (quad.rect, quad.bg))
            .collect();
        assert!(
            rules.contains(&([EDGES.0, foot - 1.0, 400.0, 1.0], theme.section_rule)),
            "{rules:?}"
        );
        assert!(
            rules.contains(&([EDGES.0, foot, 400.0, 1.0], theme.section_highlight)),
            "{rules:?}"
        );
    }

    #[test]
    fn a_long_title_gives_way_to_the_count_and_the_key() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let title = "A section title far too long to fit beside its count and its key";
        let section = SettingSection::new(title).count(12).action("Add Rule", ADD);
        let key = section
            .action_rect(EDGES, TOP, &mut DrawList::new(), &styles)
            .expect("a key");
        let list = drawn(&section);
        let block = text(&list, &title.to_uppercase());
        let count = text(&list, "12");
        assert!(block.max_width < key.x - GAP - EDGES.0);
        let mut measure = DrawList::new();
        let count_w = measure.measure_block(count).0;
        assert!(
            count.x + count_w <= key.x - GAP + 0.01,
            "{} {count_w} {}",
            count.x,
            key.x
        );
    }

    #[test]
    fn the_action_key_sits_at_the_right_and_reports_a_press() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let section = SettingSection::new("Rules").action("Add Rule", ADD);
        let key = section
            .action_rect(EDGES, TOP, &mut DrawList::new(), &styles)
            .expect("a key");
        // A 18px face on its plinth, centred on the 28px strip.
        assert_eq!(key.right(), EDGES.1);
        assert_eq!(key.height, 18.0 + theme.travel);
        assert_eq!(key.y, TOP + 10.0 + (28.0 - key.height) / 2.0);
        let list = drawn(&section);
        assert_eq!(text(&list, "Add Rule").font_size, 10.5);

        let mut ui = UiState::new();
        let at = InputState {
            mouse_x: key.x + key.width / 2.0,
            mouse_y: key.y + key.height / 2.0,
            ..InputState::default()
        };
        assert!(!frame(&section, &mut ui, at.clone()).1);
        let down = InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at.clone()
        };
        let mut pressed = frame(&section, &mut ui, down).1;
        let up = InputState {
            mouse_released: true,
            ..at
        };
        pressed |= frame(&section, &mut ui, up).1;
        assert!(pressed);
    }

    #[test]
    fn a_crumb_names_the_page_after_the_tab() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let list = drawn(&SettingSection::new("Network").crumb("Servers"));
        let tab = text(&list, "NETWORK");
        let separator = text(&list, &CRUMB_SEPARATOR.to_uppercase());
        let page = text(&list, "SERVERS");
        assert_eq!(
            separator.color,
            crate::color::text_color(styles.ink(Ink::Dim))
        );
        assert!(tab.x < separator.x && separator.x < page.x);
    }
}
