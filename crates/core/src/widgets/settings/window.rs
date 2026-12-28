//! The settings view in a window of its own: a movable, resizable window over
//! a dimmed screen, on a modal layer that keeps the screen below from seeing
//! the pointer while it is open.

use super::schema::SettingsSchema;
use super::values::SettingsValues;
use super::view::{SettingsFrame, SettingsHooks, SettingsOutput, SettingsState, SettingsView};
use crate::layout::Rect;
use crate::{DragId, DrawContext, LayerStack, StyleKey, StyleResolver, Window, WindowState};

/// The window's size when it first opens, shrunk to fit the screen.
pub const SETTINGS_WINDOW_SIZE: [f32; 2] = [760.0, 520.0];
/// The smallest the window can be resized to.
pub const SETTINGS_WINDOW_MIN_SIZE: [f32; 2] = [560.0, 380.0];

/// What a [`SettingsWindow`] keeps between frames: whether it is open, where
/// it is, and its view's [`SettingsState`].
#[derive(Default)]
pub struct SettingsWindowState {
    open: bool,
    window: Option<WindowState>,
    /// The view inside the window.
    pub view: SettingsState,
}

impl SettingsWindowState {
    /// A closed window.
    pub fn new() -> Self {
        Self::default()
    }

    /// Open the window where it last was, centred on the screen the first
    /// time.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Close the window, ending any wait for a binding's key.
    pub fn close(&mut self) {
        self.open = false;
        self.view.stop_listening();
    }

    /// Whether the window is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Open the window on the page `page_id`. Returns false, changing
    /// nothing, when `schema` has no such page.
    pub fn show_page(&mut self, schema: &SettingsSchema, page_id: &str) -> bool {
        if !self.view.show_page(schema, page_id) {
            return false;
        }
        self.open();
        true
    }

    /// Open the window searching for `query`.
    pub fn show_search(&mut self, query: &str) {
        self.view.show_search(query);
        self.open();
    }

    /// Push the window's modal layer, which takes the pointer from everything
    /// below it. Call before the screen below resolves its input
    /// ([`LayerStack::input_for_base`]); draw the window into the layer it
    /// returns. `None` while the window is closed.
    pub fn push_layer(&self, layers: &mut LayerStack, screen: Rect) -> Option<usize> {
        if !self.open {
            return None;
        }
        let layer = layers.push_modal(screen);
        layers.pop_layer();
        Some(layer)
    }

    /// Where the window is, once it has been drawn.
    pub fn window_rect(&self) -> Option<Rect> {
        self.window.map(|window| window.rect)
    }
}

/// A [`SettingsView`] in a window over a dimmed screen. Built each frame:
/// what lasts is in a [`SettingsWindowState`].
///
/// The window moves and resizes through the screen's
/// [`DragCapture`](crate::DragCapture); run the host's
/// [`DragTracker`](crate::DragTracker) before drawing, as for any
/// [`Window`].
pub struct SettingsWindow<'v, 'a> {
    view: SettingsView<'v, 'a>,
    title: &'v str,
    id: DragId,
}

impl<'v, 'a> SettingsWindow<'v, 'a> {
    /// A window titled `title` holding a view of `schema`.
    pub fn new(schema: SettingsSchema<'a>, title: &'v str) -> Self {
        Self {
            view: SettingsView::new(schema),
            title,
            id: 0x5E77_F000,
        }
    }

    /// Ask `hooks` what the schema cannot say ([`SettingsView::hooks`]).
    pub fn hooks(mut self, hooks: &'v mut dyn SettingsHooks) -> Self {
        self.view = self.view.hooks(hooks);
        self
    }

    /// Draw the view's footer (default on).
    pub fn footer(mut self, footer: bool) -> Self {
        self.view = self.view.footer(footer);
        self
    }

    /// How wide the view's page list is ([`SettingsView::nav_width`]).
    pub fn nav_width(mut self, width: f32) -> Self {
        self.view = self.view.nav_width(width);
        self
    }

    /// The window's drag id; it also takes `id + 1` for its resize grip.
    /// Default `0x5E77_F000`.
    pub fn id(mut self, id: DragId) -> Self {
        self.id = id;
        self
    }

    /// The view inside the window, for [`SettingsView::picked`].
    pub fn view(&self) -> &SettingsView<'v, 'a> {
        &self.view
    }

    /// Draw the window over `screen` for one frame. `frame` draws into the
    /// layer from [`SettingsWindowState::push_layer`], with that layer's
    /// input. Closing it (its close key, or B / Escape with nothing left to
    /// step back from) closes `state` and sets [`SettingsOutput::close`].
    pub fn draw(
        &mut self,
        screen: Rect,
        values: &mut SettingsValues,
        state: &mut SettingsWindowState,
        frame: SettingsFrame,
    ) -> SettingsOutput<'a> {
        if !state.open {
            return SettingsOutput::default();
        }
        let SettingsFrame {
            list,
            input,
            ui_state,
            theme,
            layer,
            pad,
        } = frame;
        let styles = StyleResolver::new(theme);
        list.quad(
            screen.x,
            screen.y,
            screen.width,
            screen.height,
            styles.color(StyleKey::Scrim),
        );
        let window = state
            .window
            .get_or_insert_with(|| WindowState::centered(screen, SETTINGS_WINDOW_SIZE));
        let size = ui_state.screen();
        let out = {
            let crate::UiState {
                focus,
                drag,
                cursor,
                interactions,
                ..
            } = &mut *ui_state;
            let mut cx = DrawContext::new(list, focus, theme, input, size[0], size[1])
                .with_active_layer(layer)
                .with_interactions(interactions)
                .with_cursor(cursor);
            Window::new(self.id, self.title)
                .bounds(screen)
                .resizable(true)
                .min_size(SETTINGS_WINDOW_MIN_SIZE)
                .draw(window, drag, &mut cx)
        };
        if out.close_clicked {
            state.close();
            return SettingsOutput {
                close: true,
                ..SettingsOutput::default()
            };
        }
        // The theme's window fill can be see-through; settings over a busy
        // screen need a solid one.
        let [red, green, blue, _] = styles.color(StyleKey::Panel);
        let body = out.body;
        list.quad(
            body.x,
            body.y,
            body.width,
            body.height,
            [red, green, blue, 1.0],
        );
        let frame = SettingsFrame {
            list,
            input,
            ui_state,
            theme,
            layer,
            pad,
        };
        let out = self.view.draw(body, values, &mut state.view, frame);
        if out.close {
            state.close();
        }
        out
    }
}
