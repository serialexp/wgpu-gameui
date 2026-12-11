//! One labelled field of a list's editor; see [`SettingField`].

use super::page_list::carved;
use crate::layout::Rect;
use crate::{DrawList, Ink, StyleKey, StyleResolver, TextBlock, TextSize};

/// The label's column and the gap after it.
pub const FIELD_LABEL_W: f32 = 92.0;
const COLUMN_GAP: f32 = 10.0;
/// How far the label sits below the control's top, so it reads on the
/// control's line.
const LABEL_TOP: f32 = 4.0;
/// The gap between the control and each line under it.
const LINE_GAP: f32 = 4.0;
/// The lines' leading (Forge's `lineHeight: 1.4`).
const LINE_LEADING: f32 = 1.4;
/// The label's leading, as a setting row's.
const LABEL_LEADING: f32 = 1.25;

/// One labelled field in a [`SettingList`](super::SettingList) editor (Forge
/// `SettingField`): the label in a 92 px column, carved, 4 px down; the app's
/// control 10 px after it; and under the control, 4 px apart, the errors in
/// the danger ink or, while there are none, the hint in the muted ink.
///
/// The field lays out; the app draws the control in the rect
/// [`draw`](Self::draw) gives back:
///
/// ```ignore
/// let field = SettingField::new("Address").hint("ws:// or wss://");
/// // When planning the row:
/// let height = field.height(width, CONTROL_H, list, layout.styles);
/// // When drawing it:
/// let control = field.draw((left, right), top, CONTROL_H, ui.list(), frame.styles);
/// ui.text_input_with(/* … in `control` … */);
/// ```
#[derive(Clone, Debug, Default)]
pub struct SettingField<'a> {
    label: &'a str,
    hint: Option<&'a str>,
    errors: Vec<&'a str>,
}

impl<'a> SettingField<'a> {
    /// A field labelled `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            ..Self::default()
        }
    }

    /// The line under the control while there is no error. An empty hint
    /// shows nothing.
    pub fn hint(mut self, text: &'a str) -> Self {
        self.hint = (!text.is_empty()).then_some(text);
        self
    }

    /// One more error under the control. Errors replace the hint.
    pub fn error(mut self, text: &'a str) -> Self {
        if !text.is_empty() {
            self.errors.push(text);
        }
        self
    }

    /// Whether the field shows an error, for drawing its control as invalid.
    pub fn invalid(&self) -> bool {
        !self.errors.is_empty()
    }

    /// The control's rect when the field is drawn from `top` between `left`
    /// and `right`, `control_height` tall.
    pub fn control_rect((left, right): (f32, f32), top: f32, control_height: f32) -> Rect {
        let x = left + FIELD_LABEL_W + COLUMN_GAP;
        Rect::new(x, top, (right - x).max(0.0), control_height)
    }

    /// How tall the field is at `width` with a control `control_height`
    /// tall: the control and the lines under it, or the label where it
    /// wraps taller.
    pub fn height(
        &self,
        width: f32,
        control_height: f32,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> f32 {
        let (label, lines) = self.blocks((0.0, width), 0.0, control_height, list, styles);
        let label_bottom = list.measure_block(&label).1 + LABEL_TOP;
        let lines_bottom = lines.last().map_or(control_height, |block| {
            block.y + list.measure_block(block).1
        });
        label_bottom.max(lines_bottom)
    }

    /// Draw the label and the lines from `top` between `left` and `right`,
    /// and give back the rect the control goes in.
    pub fn draw(
        &self,
        edges: (f32, f32),
        top: f32,
        control_height: f32,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> Rect {
        let (label, lines) = self.blocks(edges, top, control_height, list, styles);
        list.text(carved(label));
        for line in lines {
            list.text(line);
        }
        Self::control_rect(edges, top, control_height)
    }

    /// The label's block and the lines' blocks, each line placed under the
    /// one before it.
    fn blocks(
        &self,
        edges: (f32, f32),
        top: f32,
        control_height: f32,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> (TextBlock, Vec<TextBlock>) {
        let size = styles.text_size(TextSize::Row);
        let label = TextBlock::new(self.label, edges.0, top + LABEL_TOP)
            .with_size(size)
            .with_line_height(size * LABEL_LEADING)
            .with_color_f32(styles.ink(Ink::Row))
            .with_max_width(FIELD_LABEL_W);
        let control = Self::control_rect(edges, top, control_height);
        let (texts, color) = match self.errors.is_empty() {
            true => (self.hint.as_slice().to_vec(), styles.ink(Ink::Muted)),
            false => (self.errors.clone(), styles.color(StyleKey::DangerHint)),
        };
        let dense = styles.text_size(TextSize::Dense);
        let mut y = control.bottom();
        let lines = texts
            .into_iter()
            .map(|text| {
                y += LINE_GAP;
                let block = TextBlock::new(text, control.x, y)
                    .with_size(dense)
                    .with_line_height(dense * LINE_LEADING)
                    .with_color_f32(color)
                    .with_max_width(control.width);
                y += list.measure_block(&block).1;
                block
            })
            .collect();
        (label, lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    const EDGES: (f32, f32) = (20.0, 420.0);
    const TOP: f32 = 50.0;
    const CONTROL_H: f32 = 22.0;

    fn drawn(field: &SettingField) -> (DrawList, Rect) {
        let theme = Theme::forge();
        let mut list = DrawList::new();
        let rect = field.draw(
            EDGES,
            TOP,
            CONTROL_H,
            &mut list,
            &StyleResolver::new(&theme),
        );
        (list, rect)
    }

    fn text<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
        list.texts
            .iter()
            .find(|block| block.content == content)
            .unwrap_or_else(|| panic!("no {content:?} drawn"))
    }

    #[test]
    fn the_control_sits_after_the_92px_label_column_and_a_10px_gap() {
        let (list, control) = drawn(&SettingField::new("Address"));
        assert_eq!(control, Rect::new(122.0, TOP, 298.0, CONTROL_H));
        let label = text(&list, "Address");
        assert_eq!((label.x, label.y), (EDGES.0, TOP + 4.0));
        assert_eq!(label.font_size, 11.0);
        assert_eq!(label.max_width, 92.0);
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        assert_eq!(label.color, crate::color::text_color(styles.ink(Ink::Row)));
        assert!(label.shadow.is_some(), "carved");
    }

    #[test]
    fn the_hint_sits_4px_under_the_control_in_the_muted_ink() {
        let field = SettingField::new("Address").hint("ws:// or wss://");
        let (list, control) = drawn(&field);
        let hint = text(&list, "ws:// or wss://");
        assert_eq!((hint.x, hint.y), (control.x, control.bottom() + 4.0));
        assert_eq!(hint.font_size, 10.5);
        assert!(
            (hint.line_height - 14.7).abs() < 1e-4,
            "{}",
            hint.line_height
        );
        assert_eq!(hint.max_width, control.width);
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        assert_eq!(hint.color, crate::color::text_color(styles.ink(Ink::Muted)));
        assert!(!field.invalid());
    }

    #[test]
    fn errors_replace_the_hint_each_4px_under_the_last() {
        let field = SettingField::new("Address")
            .hint("ws:// or wss://")
            .error("Needs a scheme.")
            .error("Port out of range.");
        assert!(field.invalid());
        let (list, control) = drawn(&field);
        assert!(
            list.texts
                .iter()
                .all(|block| block.content != "ws:// or wss://")
        );
        let first = text(&list, "Needs a scheme.");
        let second = text(&list, "Port out of range.");
        let theme = Theme::forge();
        assert_eq!(first.y, control.bottom() + 4.0);
        let mut measure = DrawList::new();
        let first_h = measure.measure_block(first).1;
        assert_eq!(second.y, first.y + first_h + 4.0);
        assert_eq!(first.color, crate::color::text_color(theme.danger_hint));
    }

    #[test]
    fn the_height_is_the_control_and_its_lines_or_the_labels_wrap() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        let width = EDGES.1 - EDGES.0;
        let bare = SettingField::new("Name");
        assert_eq!(bare.height(width, CONTROL_H, &mut list, &styles), CONTROL_H);
        let hinted = SettingField::new("Name").hint("Shown in the tray.");
        let line = 10.5 * 1.4;
        let height = hinted.height(width, CONTROL_H, &mut list, &styles);
        assert!((height - (CONTROL_H + 4.0 + line)).abs() < 0.01, "{height}");
        // A short control under a label that wraps: the label sets the height.
        let long = SettingField::new("A label far too long for its column");
        let height = long.height(width, 10.0, &mut list, &styles);
        let (long_list, _) = drawn(&long);
        let label = text(&long_list, "A label far too long for its column");
        let label_h = list.measure_block(label).1;
        assert!(label_h >= 2.0 * 11.0 * 1.25, "wraps: {label_h}");
        assert_eq!(height, 4.0 + label_h);
        // Empty texts show nothing.
        let (list, _) = drawn(&SettingField::new("Name").hint("").error(""));
        assert_eq!(list.texts.len(), 1);
    }
}
