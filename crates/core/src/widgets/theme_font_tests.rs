//! Text placed by its width is measured in the font it is drawn in. The theme
//! font here is the bundled mono, whose advances are far from the default
//! sans, so a width measured in the wrong one lands visibly off.

use super::popover::{POPOVER_CONTENT_TOP, POPOVER_PAD, draw_sheet, measure_sheet_height};
use super::*;
use crate::layout::Rect;
use crate::{
    Align, DocTab, DrawList, FocusState, FontHandle, InputState, ScrollState, StyleKey,
    StyleResolver, TextBlock, Theme,
};

const AT: Rect = Rect {
    x: 10.0,
    y: 20.0,
    width: 300.0,
    height: 24.0,
};

fn mono_theme() -> Theme {
    let mut theme = Theme::forge();
    theme.font = Some(FontHandle(crate::text::BUNDLED_MONO_FAMILY.into()));
    theme
}

fn idle() -> InputState {
    InputState {
        mouse_x: -100.0,
        mouse_y: -100.0,
        ..Default::default()
    }
}

/// Draw with a context in the mono theme.
fn drawn(draw: impl FnOnce(&mut DrawContext)) -> DrawList {
    let theme = mono_theme();
    let input = idle();
    let mut list = DrawList::new();
    let mut focus = FocusState::new();
    draw(&mut DrawContext::new(
        &mut list, &mut focus, &theme, &input, 800.0, 600.0,
    ));
    list
}

/// Where the text `content` was drawn: its left edge and its width as drawn.
fn span(list: &mut DrawList, content: &str) -> (f32, f32) {
    let block: TextBlock = list
        .texts
        .iter()
        .find(|text| text.content == content)
        .unwrap_or_else(|| panic!("{content:?} was not drawn"))
        .clone();
    let width = list.measure_block(&block).0;
    let sans = list
        .measure_text_with_font(&block.content, block.font_size, None, None)
        .0;
    assert!((width - sans).abs() > 0.5, "the fonts must differ in width");
    (block.x, width)
}

#[track_caller]
fn assert_centred(list: &mut DrawList, content: &str, center: f32) {
    let (x, width) = span(list, content);
    assert!(
        (x + width / 2.0 - center).abs() < 0.01,
        "{content:?} is centred on {}, not {center}",
        x + width / 2.0
    );
}

#[track_caller]
fn assert_ends_at(list: &mut DrawList, content: &str, right: f32) {
    let (x, width) = span(list, content);
    assert!(
        (x + width - right).abs() < 0.01,
        "{content:?} ends at {}, not {right}",
        x + width
    );
}

#[test]
fn centred_labels_are_centred() {
    let center = AT.x + AT.width / 2.0;

    let mut list = drawn(|cx| {
        let s = cx.styles();
        panel::label_centered_at(cx.draw_list, &s, "Illicit lilt", AT);
    });
    assert_centred(&mut list, "Illicit lilt", center);

    let mut list = drawn(|cx| {
        let s = cx.styles();
        let input = idle();
        Tabs::new(&["Illicit lilt"]).draw(AT, 0, cx.draw_list, &s, &input, None);
    });
    assert_centred(&mut list, "Illicit lilt", center);

    let mut list = drawn(|cx| {
        let tabs = [DocTab {
            label: "Illicit lilt",
            dirty: false,
        }];
        draw_doc_tabs(AT, &tabs, 0, cx);
    });
    assert_centred(&mut list, "Illicit lilt", center);

    let mut list = drawn(|cx| {
        Pager::new().draw(110, 111, AT, cx);
    });
    assert_centred(&mut list, "111 / 111", center);

    let mut list = drawn(|cx| {
        let s = cx.styles();
        ProgressBar::new(0.42)
            .with_text(true)
            .draw(AT, cx.draw_list, &s);
    });
    assert_centred(&mut list, "42%", center);
}

#[test]
fn a_keycap_fits_its_label() {
    let mut cap = Rect::default();
    let mut list = drawn(|cx| {
        let s = cx.styles();
        cap = keycap(cx.draw_list, &s, AT, "Ctrl+Shift+Tab", 0.0);
    });
    assert_centred(&mut list, "Ctrl+Shift+Tab", cap.x + cap.width / 2.0);
    let (_, width) = span(&mut list, "Ctrl+Shift+Tab");
    assert!((cap.width - width - 10.0).abs() < 0.01);
}

#[test]
fn table_cells_keep_to_their_column_edge() {
    let columns = [TableColumn::new("Illicit", ColumnWidth::Flex(1.0)).with_align(Align::Right)];
    let rows = [vec![TableCell::new("little lilt")]];
    let theme = mono_theme();
    let s = StyleResolver::new(&theme);
    let mut list = DrawList::new();
    let table = Rect {
        height: 200.0,
        ..AT
    };
    Table::new(&columns).draw(
        table,
        &rows,
        &mut ScrollState::default(),
        &mut list,
        &s,
        &mut idle(),
    );
    assert_ends_at(&mut list, "Illicit", table.right() - 4.0);
    assert_ends_at(&mut list, "little lilt", table.right() - 4.0);
}

#[test]
fn breadcrumb_segments_follow_on_from_each_other() {
    let trail = ["Illicit", "lilting"];
    let mut list = drawn(|cx| {
        Breadcrumb::new(&trail).with_gap(5.0).draw(AT, cx);
    });
    let (first, first_w) = span(&mut list, "Illicit");
    let (slash, slash_w) = span(&mut list, "/");
    let (second, second_w) = span(&mut list, "lilting");
    assert!((slash - (first + first_w + 5.0)).abs() < 0.01);
    assert!((second - (slash + slash_w + 5.0)).abs() < 0.01);

    let theme = mono_theme();
    let whole = Breadcrumb::new(&trail)
        .with_gap(5.0)
        .intrinsic_width(&mut list, &StyleResolver::new(&theme));
    assert!((whole - (second + second_w - first)).abs() < 0.01);
}

#[test]
fn a_popover_is_tall_enough_for_the_lines_it_wraps() {
    let theme = mono_theme();
    let s = StyleResolver::new(&theme);
    // Fits one line in the default sans, not in the mono.
    let line = "illicit little lilting filling till";
    let mut list = DrawList::new();
    let size = s.scalar(StyleKey::FontSize);
    let sans = list.measure_text_with_font(line, size, None, None).0;
    let width = sans + 4.0 + POPOVER_PAD * 2.0;

    let height = measure_sheet_height(width, "Title", &[line], &mut list, &s);
    let body = Rect::new(0.0, 0.0, width, height);
    draw_sheet(body, PopoverSide::Below, "Title", &[line], &mut list, &s);
    let block = list
        .texts
        .iter()
        .find(|text| text.content == line)
        .expect("the line is drawn")
        .clone();
    let drawn = list.measure_block(&block).1;
    assert!(drawn > block.line_height * 1.5, "the line must wrap");
    assert!(height >= POPOVER_CONTENT_TOP + drawn + POPOVER_PAD);
}
