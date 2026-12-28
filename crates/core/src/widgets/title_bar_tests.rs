//! The OS window's title strip: where its keys sit and what they ask for,
//! where a press moves the window, the title, the focus line, the band that
//! resizes the window and a double-click on the strip.

use std::time::{Duration, Instant};

use super::*;
use crate::color::text_color;
use crate::{FocusState, InputState, Theme};

const W: f32 = 1200.0;
const H: f32 = 800.0;

fn bar() -> Rect {
    Rect::new(0.0, 0.0, W, TITLE_BAR_HEIGHT)
}

fn input_at(x: f32, y: f32, down: bool, clicked: bool) -> InputState {
    InputState {
        mouse_x: x,
        mouse_y: y,
        mouse_down: down,
        mouse_clicked: clicked,
        ..Default::default()
    }
}

fn away() -> InputState {
    input_at(-50.0, -50.0, false, false)
}

/// Draw `strip` across the top of a `W` wide window under `input`.
fn draw(strip: TitleStrip, input: &InputState) -> (DrawList, Option<WindowControl>) {
    let theme = Theme::forge();
    let mut list = DrawList::new();
    let mut focus = FocusState::new();
    let pressed = {
        let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, input, W, H);
        strip.draw(bar(), &mut ctx)
    };
    (list, pressed)
}

fn title<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
    list.texts
        .iter()
        .find(|block| block.content == content)
        .unwrap_or_else(|| panic!("no {content:?} drawn"))
}

/// Whether a full-width rect of `color` spans the rows `top..bottom`.
fn painted(list: &DrawList, color: [f32; 4], top: f32, bottom: f32) -> bool {
    list.chrome_instances()
        .any(|quad| quad.bg == color && quad.rect == [0.0, top, W, bottom - top])
}

fn centre(rect: Rect) -> (f32, f32) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

#[test]
fn the_keys_sit_at_the_trailing_end_close_last() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let keys = CaptionKeys::All;
    let close = keys.rect(WindowControl::Close, bar(), &s).unwrap();
    let max = keys.rect(WindowControl::ToggleMaximise, bar(), &s).unwrap();
    let min = keys.rect(WindowControl::Minimise, bar(), &s).unwrap();
    assert_eq!(close.right(), W - 5.0);
    assert_eq!(close.width, 26.0);
    assert_eq!(max.right(), close.x - 5.0);
    assert_eq!((max.width, min.width), (22.0, 22.0));
    assert_eq!(min.right(), max.x, "the split key's halves touch");
    assert_eq!(keys.width(), W - min.x);
    // Centred below the focus line, above the foot rule.
    let height = IconKey::glyph("x", IconKey::status_size(&s)).outer_size(&s)[1];
    assert_eq!(close.height, height);
    assert_eq!(
        close.y - FOCUS_LINE,
        TITLE_BAR_HEIGHT - 1.0 - close.bottom()
    );
    assert_eq!((min.y, max.y), (close.y, close.y));
}

#[test]
fn keys_taller_than_the_strip_shrink_to_clear_its_focus_line_and_rule() {
    let theme = Theme::overlay();
    let s = StyleResolver::new(&theme);
    assert!(IconKey::status_size(&s) >= TITLE_BAR_HEIGHT);
    for control in CaptionKeys::All.controls() {
        let key = CaptionKeys::All.rect(*control, bar(), &s).unwrap();
        assert!(key.y > FOCUS_LINE, "{key:?}");
        assert!(key.bottom() < TITLE_BAR_HEIGHT - 1.0, "{key:?}");
    }
}

#[test]
fn a_close_only_window_has_just_the_close_key() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let keys = CaptionKeys::Close;
    assert_eq!(keys.rect(WindowControl::Minimise, bar(), &s), None);
    assert_eq!(keys.rect(WindowControl::ToggleMaximise, bar(), &s), None);
    let close = keys.rect(WindowControl::Close, bar(), &s).unwrap();
    assert_eq!(close.right(), W - 5.0);
    assert_eq!(keys.width(), 31.0);
    assert_eq!(
        keys.area(bar()),
        Rect::new(W - 31.0, 0.0, 31.0, TITLE_BAR_HEIGHT)
    );
}

#[test]
fn the_caption_keys_ask_the_window_for_what_they_say() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let strip = TitleStrip::new("Settings").own_frame(true);
    for control in CaptionKeys::All.controls() {
        let rect = CaptionKeys::All.rect(*control, bar(), &s).unwrap();
        let (x, y) = centre(rect);
        assert_eq!(draw(strip, &input_at(x, y, true, true)).1, Some(*control));
    }
    assert_eq!(draw(strip, &input_at(100.0, 10.0, true, true)).1, None);
}

#[test]
fn without_a_frame_of_its_own_the_strip_draws_no_keys_or_focus_line() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let strip = TitleStrip::new("Settings")
        .own_frame(false)
        .state(FrameState {
            maximised: false,
            focused: true,
        });
    let close = CaptionKeys::All
        .rect(WindowControl::Close, bar(), &s)
        .unwrap();
    let (x, y) = centre(close);
    let (list, pressed) = draw(strip, &input_at(x, y, true, true));
    assert_eq!(pressed, None);
    assert!(!painted(&list, s.color(StyleKey::Accent), 0.0, FOCUS_LINE));
    assert_eq!(strip.keys_area(bar()), None);
    assert!(
        strip.drags_window_at(bar(), x, y),
        "the whole strip moves it"
    );
}

#[test]
fn the_window_moves_from_the_strip_but_not_its_keys() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let strip = TitleStrip::new("Settings").own_frame(true);
    let keys = CaptionKeys::All.area(bar());
    assert!(strip.drags_window_at(bar(), 30.0, 10.0));
    assert!(
        strip.drags_window_at(bar(), keys.x - 1.0, 10.0),
        "right up to the keys"
    );
    let (x, y) = centre(
        CaptionKeys::All
            .rect(WindowControl::Close, bar(), &s)
            .unwrap(),
    );
    assert!(!strip.drags_window_at(bar(), x, y), "the close key");
    assert!(
        !strip.drags_window_at(bar(), 30.0, TITLE_BAR_HEIGHT + 2.0),
        "below the strip"
    );
}

#[test]
fn the_title_starts_after_the_inset_in_carved_title_ink() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let (list, _) = draw(TitleStrip::new("Settings").own_frame(true), &away());
    let block = title(&list, "Settings");
    assert_eq!(block.x, 10.0);
    assert_eq!(block.font_size, 11.5);
    assert_eq!(block.weight, Weight::MEDIUM);
    assert_eq!(block.color, text_color(s.ink(Ink::Title)));
    assert!(block.shadow.is_some(), "carved");

    let (list, _) = draw(
        TitleStrip::new("Settings").inset(68.0).own_frame(false),
        &away(),
    );
    assert_eq!(title(&list, "Settings").x, 68.0, "after the traffic lights");
}

#[test]
fn a_long_title_stops_short_of_the_keys() {
    let long = "A very long window title ".repeat(80);
    let strip = TitleStrip::new(&long).own_frame(true);
    let (list, _) = draw(strip, &away());
    let block = title(&list, &long);
    let keys = CaptionKeys::All.area(bar());
    assert_eq!(block.max_width, keys.x - 8.0 - 10.0);
    assert!(block.ellipsize, "cut with an ellipsis, not wrapped");
}

#[test]
fn the_focus_line_is_the_accent_while_focused_and_dark_while_not() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let accent = s.color(StyleKey::Accent);
    let off = s.title_bar().focus_line_off;
    let strip = TitleStrip::new("Settings").own_frame(true);
    let focused = FrameState {
        maximised: false,
        focused: true,
    };
    let (list, _) = draw(strip.state(focused), &away());
    assert!(painted(&list, accent, 0.0, FOCUS_LINE));
    let (list, _) = draw(strip, &away());
    assert!(painted(&list, off, 0.0, FOCUS_LINE));
    assert!(!painted(&list, accent, 0.0, FOCUS_LINE));
}

#[test]
fn the_strip_has_a_highlight_under_its_top_and_a_rule_at_its_foot() {
    let theme = Theme::forge();
    let s = StyleResolver::new(&theme);
    let chrome = s.title_bar();
    let (list, _) = draw(TitleStrip::new("Settings").own_frame(true), &away());
    assert!(painted(
        &list,
        chrome.highlight.color,
        FOCUS_LINE,
        FOCUS_LINE + 1.0
    ));
    assert!(painted(
        &list,
        chrome.rule.color,
        TITLE_BAR_HEIGHT - 1.0,
        TITLE_BAR_HEIGHT
    ));
    let (list, _) = draw(TitleStrip::new("Settings").own_frame(false), &away());
    assert!(
        painted(&list, chrome.highlight.color, 0.0, 1.0),
        "at the very top"
    );
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn the_close_key_is_red_only_while_focused_and_maximise_shows_restore() {
    use crate::render::PhosphorIcon;
    let strip = TitleStrip::new("Settings").own_frame(true);
    let icons = |state| {
        let (list, _) = draw(strip.state(state), &away());
        list.icons_msdf
            .iter()
            .map(|i| (i.glyph, i.tint))
            .collect::<Vec<_>>()
    };
    let rest = icons(FrameState::default());
    let focused = icons(FrameState {
        maximised: false,
        focused: true,
    });
    assert_eq!(rest.len(), 3);
    assert_eq!(rest[0].1, focused[0].1, "minimise keeps its ink");
    assert_ne!(rest[2].1, focused[2].1, "close turns red");
    let maximised = icons(FrameState {
        maximised: true,
        focused: false,
    });
    assert_eq!(Some(rest[1].0), PhosphorIcon::Square.glyph());
    assert_eq!(Some(maximised[1].0), PhosphorIcon::Copy.glyph());
    assert_eq!(Some(rest[2].0), PhosphorIcon::X.glyph());
}

#[test]
fn each_edge_resizes_from_its_own_side() {
    let at = |x, y| resize_edge_at(x, y, W, H, None);
    assert_eq!(at(2.0, 400.0), Some(ResizeEdge::West));
    assert_eq!(at(W - 2.0, 400.0), Some(ResizeEdge::East));
    assert_eq!(at(600.0, 2.0), Some(ResizeEdge::North));
    assert_eq!(at(600.0, H - 2.0), Some(ResizeEdge::South));
}

#[test]
fn each_corner_resizes_both_ways() {
    let at = |x, y| resize_edge_at(x, y, W, H, None);
    assert_eq!(at(2.0, 2.0), Some(ResizeEdge::NorthWest));
    assert_eq!(at(W - 2.0, 2.0), Some(ResizeEdge::NorthEast));
    assert_eq!(at(2.0, H - 2.0), Some(ResizeEdge::SouthWest));
    assert_eq!(at(W - 2.0, H - 2.0), Some(ResizeEdge::SouthEast));
}

#[test]
fn the_middle_of_the_window_is_not_an_edge() {
    assert_eq!(resize_edge_at(600.0, 400.0, W, H, None), None);
    assert_eq!(resize_edge_at(RESIZE_BAND + 1.0, 400.0, W, H, None), None);
}

#[test]
fn the_caption_keys_keep_the_band_clear() {
    let keys = CaptionKeys::All.area(bar());
    assert_eq!(resize_edge_at(W - 2.0, 2.0, W, H, Some(keys)), None);
    assert_eq!(
        resize_edge_at(W - 2.0, 2.0, W, H, None),
        Some(ResizeEdge::NorthEast),
        "the same point is a corner without the keys"
    );
}

#[test]
fn the_pointer_shows_the_way_the_window_will_go() {
    assert_eq!(ResizeEdge::East.cursor(), CursorIcon::EwResize);
    assert_eq!(ResizeEdge::North.cursor(), CursorIcon::NsResize);
    assert_eq!(ResizeEdge::NorthWest.cursor(), CursorIcon::NwseResize);
    assert_eq!(ResizeEdge::SouthWest.cursor(), CursorIcon::NeswResize);
}

#[test]
fn a_maximised_window_or_a_platform_frame_does_not_resize_from_its_edges() {
    let mut bar = TitleBar::default();
    let edge = bar.resize_edge([2.0, 400.0], [W, H], None);
    assert_eq!(edge, OWN_FRAME.then_some(ResizeEdge::West));
    bar.maximised = true;
    assert_eq!(bar.resize_edge([2.0, 400.0], [W, H], None), None);
}

#[test]
fn a_second_press_soon_after_the_first_on_the_same_spot_is_a_double_click() {
    let mut bar = TitleBar::default();
    let first = Instant::now();
    assert!(!bar.double_press([30.0, 10.0], first));
    assert!(bar.double_press([31.0, 13.0], first + Duration::from_millis(200)));
    assert!(
        !bar.double_press([31.0, 13.0], first + Duration::from_millis(300)),
        "a double-click counts once; the press after it starts another"
    );
}

#[test]
fn presses_too_late_or_too_far_apart_are_not_a_double_click() {
    let start = Instant::now();
    let mut bar = TitleBar::default();
    assert!(!bar.double_press([30.0, 10.0], start));
    assert!(
        !bar.double_press([31.0, 10.0], start + Duration::from_millis(500)),
        "too late"
    );

    let mut bar = TitleBar::default();
    assert!(!bar.double_press([30.0, 10.0], start));
    assert!(
        !bar.double_press(
            [30.0 + CLICK_SLOP + 1.0, 10.0],
            start + Duration::from_millis(100)
        ),
        "too far"
    );
}

#[test]
fn the_inset_is_the_room_the_platform_buttons_take() {
    assert_eq!(TitleBar::with_inset(68.0).inset(), 68.0);
    assert_eq!(TitleBar::default().inset(), 0.0);
    assert!(!TitleBar::default().maximised());
}
