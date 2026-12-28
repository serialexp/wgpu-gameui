//! The title bar of an OS window that draws its own: the strip across the
//! top ([`TitleStrip`]), the caption keys at its trailing end
//! ([`CaptionKeys`]), the focus line along the window's top edge, and the
//! band along the window's edges that resizes it ([`resize_edge_at`]).
//!
//! On macOS the native bar is made see-through and the window's content runs
//! up under it, so the strip is the top of the window: the traffic lights sit
//! at its leading end, centred in it, and its title starts after them
//! ([`TitleStrip::inset`]). Elsewhere on Unix the window has no frame of its
//! own ([`OWN_FRAME`]): the strip's trailing end holds minimise, maximise and
//! close keys, a focus line runs along its top, and the window's edges resize
//! it. Windows keeps its native frame.
//!
//! Everything here is plain drawing and geometry. Handing a press on the
//! strip to the platform (to move or zoom the window), placing the traffic
//! lights and asking for the window attributes need the window itself, and
//! sit behind the `winit` feature on [`TitleBar`].

use std::time::{Duration, Instant};

use crate::{CLICK_SLOP, DEFAULT_DOUBLE_CLICK_THRESHOLD};

use crate::layout::Rect;
use crate::style::{Ink, StyleKey, StyleResolver};
use crate::text::TextBlock;
use crate::{CursorIcon, DrawList, Weight};

#[cfg(feature = "phosphor-icons")]
use crate::render::PhosphorIcon;

use super::material::Tone;
use super::{DrawContext, IconKey, TooltipHint, TooltipSide};

/// Whether a window has no frame of its own on this platform, so its title
/// bar, caption keys and resizing edges are the app's to draw.
pub const OWN_FRAME: bool = cfg!(all(unix, not(target_os = "macos")));

/// The strip's height, in logical pixels.
pub const TITLE_BAR_HEIGHT: f32 = 28.0;

/// The focus line along the window's top edge, in logical pixels.
pub const FOCUS_LINE: f32 = 2.0;

/// How far in from each edge the band that resizes a window reaches, in
/// logical pixels.
pub const RESIZE_BAND: f32 = 6.0;

/// The space before the title.
const PAD_LEADING: f32 = 10.0;
/// The space after the last caption key.
const PAD_TRAILING: f32 = 5.0;
/// Between the title and the keys.
const GAP: f32 = 8.0;
/// The title's size.
const TITLE_SIZE: f32 = 11.5;
/// Forge's split key: minimise and maximise, each half this wide.
const HALF_KEY_W: f32 = 22.0;
/// Forge's close key, a key of its own.
const CLOSE_KEY_W: f32 = 26.0;
/// Between the split key and the close key (`--os-caption-gap`).
const KEY_GAP: f32 = 5.0;
/// The least room above and below a key.
const KEY_MARGIN: f32 = 1.0;
/// The design's `--carve` text shadow: black at 50%, 1 px up.
const CARVE_ALPHA: u8 = 128;

/// What a caption key asks the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowControl {
    /// Minimise the window.
    Minimise,
    /// Maximise the window, or restore it when it is maximised.
    ToggleMaximise,
    /// Close the window.
    Close,
}

/// The window's state as its title bar shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameState {
    /// The window is maximised: the maximise key shows restore.
    pub maximised: bool,
    /// The window has the keyboard: the focus line is lit and the close key
    /// is red.
    pub focused: bool,
}

/// Which caption keys a window has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionKeys {
    /// Minimise and maximise on a split key, and close (a main window).
    #[default]
    All,
    /// Close only (a dialog or settings window of a fixed size).
    Close,
}

impl CaptionKeys {
    /// The keys, leading to trailing.
    pub fn controls(self) -> &'static [WindowControl] {
        match self {
            Self::All => &[
                WindowControl::Minimise,
                WindowControl::ToggleMaximise,
                WindowControl::Close,
            ],
            Self::Close => &[WindowControl::Close],
        }
    }

    /// The room the keys take at a strip's trailing end, with the space after
    /// them.
    pub fn width(self) -> f32 {
        match self {
            Self::All => HALF_KEY_W * 2.0 + KEY_GAP + CLOSE_KEY_W + PAD_TRAILING,
            Self::Close => CLOSE_KEY_W + PAD_TRAILING,
        }
    }

    /// Where `control`'s key sits in `bar`: at its trailing end, the key's
    /// height centred under the focus line. `None` for a key these keys
    /// leave out.
    pub fn rect(self, control: WindowControl, bar: Rect, styles: &StyleResolver) -> Option<Rect> {
        if !self.controls().contains(&control) {
            return None;
        }
        let face = Self::face(bar, styles);
        let height = IconKey::glyph("x", face).outer_size(styles)[1];
        let y = bar.y + FOCUS_LINE + (bar.height - FOCUS_LINE - 1.0 - height) / 2.0;
        let close = bar.right() - PAD_TRAILING - CLOSE_KEY_W;
        let maximise = close - KEY_GAP - HALF_KEY_W;
        let (x, width) = match control {
            WindowControl::Close => (close, CLOSE_KEY_W),
            WindowControl::ToggleMaximise => (maximise, HALF_KEY_W),
            WindowControl::Minimise => (maximise - HALF_KEY_W, HALF_KEY_W),
        };
        Some(Rect::new(x, y, width, height))
    }

    /// The part of `bar` the keys take, to keep clear of the resizing band.
    pub fn area(self, bar: Rect) -> Rect {
        let width = self.width().min(bar.width);
        Rect::new(bar.right() - width, bar.y, width, bar.height)
    }

    /// A key's face: the status key's, or as much of it as fits in `bar`
    /// between the focus line and the rule with a pixel to spare.
    fn face(bar: Rect, styles: &StyleResolver) -> f32 {
        let size = IconKey::status_size(styles);
        let travel = IconKey::glyph("x", size).outer_size(styles)[1] - size;
        size.min(bar.height - FOCUS_LINE - 1.0 - KEY_MARGIN * 2.0 - travel)
            .max(0.0)
    }

    /// Draw the keys at the trailing end of `bar` for a window in `state`.
    /// Returns the key pressed, if one was.
    pub fn draw(
        self,
        bar: Rect,
        state: FrameState,
        ctx: &mut DrawContext,
    ) -> Option<WindowControl> {
        let styles = ctx.styles();
        let face = Self::face(bar, &styles);
        let mut pressed = None;
        for &control in self.controls() {
            let Some(rect) = self.rect(control, bar, &styles) else {
                continue;
            };
            let tone = match control {
                WindowControl::Close if state.focused => Tone::Danger,
                _ => Tone::Default,
            };
            let hint = TooltipHint::new(label(control, state)).side(TooltipSide::Bottom);
            let key = key(control, state, face).tone(tone);
            if key.draw_with_tooltip(rect, hint, ctx).clicked {
                pressed = Some(control);
            }
        }
        pressed
    }
}

/// What `control`'s tooltip calls it.
fn label(control: WindowControl, state: FrameState) -> &'static str {
    match control {
        WindowControl::Minimise => "Minimise",
        WindowControl::ToggleMaximise if state.maximised => "Restore",
        WindowControl::ToggleMaximise => "Maximise",
        WindowControl::Close => "Close",
    }
}

/// The key for `control` on a `face` px face.
fn key(control: WindowControl, state: FrameState, face: f32) -> IconKey {
    #[cfg(feature = "phosphor-icons")]
    {
        let icon = match control {
            WindowControl::Minimise => PhosphorIcon::Minus,
            WindowControl::ToggleMaximise if state.maximised => PhosphorIcon::Copy,
            WindowControl::ToggleMaximise => PhosphorIcon::Square,
            WindowControl::Close => PhosphorIcon::X,
        };
        IconKey::new(icon, face)
    }
    #[cfg(not(feature = "phosphor-icons"))]
    {
        let glyph = match control {
            WindowControl::Minimise => "\u{2212}",
            WindowControl::ToggleMaximise if state.maximised => "\u{2750}",
            WindowControl::ToggleMaximise => "\u{25a1}",
            WindowControl::Close => "\u{00d7}",
        };
        IconKey::glyph(glyph, face)
    }
}

/// Draw the focus line across the top of `bar`: the accent while the window
/// is `focused`, the theme's dark line while it is not.
pub fn draw_focus_line(list: &mut DrawList, bar: Rect, focused: bool, styles: &StyleResolver) {
    let color = if focused {
        styles.color(StyleKey::Accent)
    } else {
        styles.title_bar().focus_line_off
    };
    list.quad(bar.x, bar.y, bar.width, FOCUS_LINE, color);
}

/// Which way a press on a window's edge resizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEdge {
    /// The top edge.
    North,
    /// The bottom edge.
    South,
    /// The right edge.
    East,
    /// The left edge.
    West,
    /// The top-right corner.
    NorthEast,
    /// The top-left corner.
    NorthWest,
    /// The bottom-right corner.
    SouthEast,
    /// The bottom-left corner.
    SouthWest,
}

impl ResizeEdge {
    /// The pointer shape over this edge: the way the window will go.
    pub fn cursor(self) -> CursorIcon {
        match self {
            Self::North | Self::South => CursorIcon::NsResize,
            Self::East | Self::West => CursorIcon::EwResize,
            Self::NorthEast | Self::SouthWest => CursorIcon::NeswResize,
            Self::NorthWest | Self::SouthEast => CursorIcon::NwseResize,
        }
    }
}

/// Which edge a press at (`x`, `y`) in a window `width` × `height` resizes
/// from, when it lands in the [`RESIZE_BAND`] along one. `keep_clear` is a
/// rect the band stays out of (the caption keys sit under the top edge).
pub fn resize_edge_at(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    keep_clear: Option<Rect>,
) -> Option<ResizeEdge> {
    if keep_clear.is_some_and(|rect| rect.contains(x, y)) {
        return None;
    }
    let west = x < RESIZE_BAND;
    let east = x >= width - RESIZE_BAND;
    let north = y < RESIZE_BAND;
    let south = y >= height - RESIZE_BAND;
    Some(match (north, south, west, east) {
        (true, _, true, _) => ResizeEdge::NorthWest,
        (true, _, _, true) => ResizeEdge::NorthEast,
        (_, true, true, _) => ResizeEdge::SouthWest,
        (_, true, _, true) => ResizeEdge::SouthEast,
        (true, _, _, _) => ResizeEdge::North,
        (_, true, _, _) => ResizeEdge::South,
        (_, _, true, _) => ResizeEdge::West,
        (_, _, _, true) => ResizeEdge::East,
        _ => return None,
    })
}

/// The Forge title strip of an OS window that draws its own title bar: the
/// window's title on a 28 px strip, with the caption keys at its trailing end
/// and the focus line along its top where the window has no frame of its own.
///
/// ```ignore
/// let bar = Rect::new(0.0, 0.0, width, TITLE_BAR_HEIGHT);
/// let strip = TitleStrip::new("Settings")
///     .inset(title_bar.inset())
///     .keys(CaptionKeys::Close)
///     .state(FrameState { maximised: title_bar.maximised(), focused });
/// if let Some(control) = strip.draw(bar, &mut ctx) {
///     // minimise, maximise or close the window
/// }
/// // When a press arrives, before the frame:
/// if strip.drags_window_at(bar, x, y) && title_bar.press(&window, [x, y], Instant::now()) {
///     return;
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct TitleStrip<'a> {
    title: &'a str,
    inset: f32,
    keys: CaptionKeys,
    own_frame: bool,
    state: FrameState,
}

impl<'a> TitleStrip<'a> {
    /// A strip titled `title`, with every caption key, framed as this
    /// platform frames a window ([`OWN_FRAME`]).
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            inset: 0.0,
            keys: CaptionKeys::All,
            own_frame: OWN_FRAME,
            state: FrameState::default(),
        }
    }

    /// Leave `inset` at the leading end for the platform's own window
    /// buttons ([`TitleBar::inset`]).
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.0);
        self
    }

    /// Which caption keys the window has.
    pub fn keys(mut self, keys: CaptionKeys) -> Self {
        self.keys = keys;
        self
    }

    /// Whether the window has no frame of its own, so the strip draws the
    /// caption keys and the focus line. Defaults to [`OWN_FRAME`]; tests set
    /// it to draw either platform's strip anywhere.
    pub fn own_frame(mut self, own_frame: bool) -> Self {
        self.own_frame = own_frame;
        self
    }

    /// The window's state: maximised, focused.
    pub fn state(mut self, state: FrameState) -> Self {
        self.state = state;
        self
    }

    /// The part of `bar` the caption keys take; `None` where the platform
    /// draws its own.
    pub fn keys_area(&self, bar: Rect) -> Option<Rect> {
        self.own_frame.then(|| self.keys.area(bar))
    }

    /// Where the title sits in `bar`: after the leading inset, up to the
    /// keys.
    pub fn title_rect(&self, bar: Rect) -> Rect {
        let left = bar.x + self.inset.max(PAD_LEADING);
        let right = match self.keys_area(bar) {
            Some(keys) => keys.x - GAP,
            None => bar.right() - PAD_TRAILING,
        };
        let top = bar.y + self.top_edge();
        Rect::new(
            left,
            top,
            (right - left).max(0.0),
            bar.height - self.top_edge() - 1.0,
        )
    }

    /// Whether a press at (`x`, `y`) lands on the strip in `bar` but on none
    /// of its keys: a press to move the window by. The host asks this when
    /// the press arrives, before the frame, so the platform can still treat
    /// it as the start of a drag.
    pub fn drags_window_at(&self, bar: Rect, x: f32, y: f32) -> bool {
        bar.contains(x, y) && !self.keys_area(bar).is_some_and(|keys| keys.contains(x, y))
    }

    /// The strip's top edge: the focus line, where the window draws one.
    fn top_edge(&self) -> f32 {
        if self.own_frame { FOCUS_LINE } else { 0.0 }
    }

    /// Draw the strip into `bar` (normally the window's width by
    /// [`TITLE_BAR_HEIGHT`], at the top). Returns the caption key pressed,
    /// if one was.
    pub fn draw(&self, bar: Rect, ctx: &mut DrawContext) -> Option<WindowControl> {
        let styles = ctx.styles();
        let chrome = styles.title_bar();
        ctx.push_debug_scope_rect(super::scope_name("TitleStrip", self.title), bar);
        let list = &mut *ctx.draw_list;
        list.paint_background_opaque(bar, chrome.background);
        let top = bar.y + self.top_edge();
        list.quad(
            bar.x,
            top,
            bar.width,
            chrome.highlight.thickness,
            chrome.highlight.color,
        );
        list.quad(
            bar.x,
            bar.bottom() - chrome.rule.thickness,
            bar.width,
            chrome.rule.thickness,
            chrome.rule.color,
        );
        if self.own_frame {
            draw_focus_line(list, bar, self.state.focused, &styles);
        }

        let room = self.title_rect(bar);
        if room.width > 0.0 && !self.title.is_empty() {
            let font = styles.theme().font.clone();
            let y =
                list.vcentered_text_y(room.y, room.height, TITLE_SIZE, font.as_ref(), self.title);
            list.text(
                TextBlock::new(self.title, room.x, y)
                    .with_size(TITLE_SIZE)
                    .with_weight(Weight::MEDIUM)
                    .with_color_f32(styles.ink(Ink::Title))
                    .with_shadow(0, 0, 0, CARVE_ALPHA, 0.0, -1.0, 0.0)
                    .with_font_opt(font)
                    .with_max_width(room.width)
                    .with_ellipsis(),
            );
        }

        let pressed = if self.own_frame {
            self.keys.draw(bar, self.state, ctx)
        } else {
            None
        };
        ctx.pop_debug_scope();
        pressed
    }
}

/// The title bar's place on the platform: the room the platform's own
/// window buttons take, whether the window is maximised, and the last press
/// on the strip, for a double-click.
///
/// With the `winit` feature it also does what needs the window: the window
/// attributes for a title bar of the app's own (`TitleBar::apply`),
/// placing macOS's traffic lights in the strip every frame
/// (`TitleBar::sync`), and handing a press on the strip to the platform to
/// move or zoom the window (`TitleBar::press`).
#[derive(Clone, Copy, Debug, Default)]
pub struct TitleBar {
    pub(crate) inset: f32,
    /// Whether the window is maximised, as of the last `sync`.
    pub(crate) maximised: bool,
    /// Where the last press on the strip was, and when.
    last_press: Option<(Instant, [f32; 2])>,
}

impl TitleBar {
    /// Window buttons taking `inset` at the leading end, as `sync` would find
    /// them on macOS: for tests, and hosts drawing without a window.
    pub fn with_inset(inset: f32) -> Self {
        Self {
            inset,
            ..Self::default()
        }
    }

    /// The room the platform's window buttons take at the strip's leading
    /// end, in logical pixels: none where they aren't in it (full screen, or
    /// not macOS).
    pub fn inset(&self) -> f32 {
        self.inset
    }

    /// Whether the window is maximised, as of the last frame.
    pub fn maximised(&self) -> bool {
        self.maximised
    }

    /// Which edge a press at `at` in a window `size` resizes from, where the
    /// window's edges are the app's ([`OWN_FRAME`]) and it isn't maximised.
    /// `keep_clear` is the caption keys' area ([`TitleStrip::keys_area`]).
    pub fn resize_edge(
        &self,
        at: [f32; 2],
        size: [f32; 2],
        keep_clear: Option<Rect>,
    ) -> Option<ResizeEdge> {
        if !OWN_FRAME || self.maximised {
            return None;
        }
        resize_edge_at(at[0], at[1], size[0], size[1], keep_clear)
    }

    /// Whether a press at `at` (logical pixels) at `now` completes a
    /// double-click: the press before it was within
    /// [`DEFAULT_DOUBLE_CLICK_THRESHOLD`] and [`CLICK_SLOP`] of it, as
    /// gameui's own clicks count. A double-click counts once; the press
    /// after it starts another.
    pub fn double_press(&mut self, at: [f32; 2], now: Instant) -> bool {
        let window = Duration::from_secs_f64(DEFAULT_DOUBLE_CLICK_THRESHOLD);
        let double = self.last_press.is_some_and(|(then, from)| {
            now.saturating_duration_since(then) <= window
                && (at[0] - from[0]).abs() <= CLICK_SLOP
                && (at[1] - from[1]).abs() <= CLICK_SLOP
        });
        self.last_press = if double { None } else { Some((now, at)) };
        double
    }
}

#[cfg(test)]
#[path = "title_bar_tests.rs"]
mod tests;
