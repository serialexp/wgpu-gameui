//! The hit scene of one surface a script draws on.

use wgpu_gameui::{InputState, InteractionScene, Layer, LayerKind};

/// What the `Ui*` widgets of one surface (the screen, or one offscreen
/// target) cover, kept from frame to frame so a click reaches only the widget
/// on top. [`UiHost`](crate::UiHost) keeps its own; a host that calls
/// [`enter`](crate::enter) itself keeps one a surface, and each frame calls
/// [`begin_frame`](Self::begin_frame), [`set_scene`](crate::set_scene) after
/// every `enter`, and [`end_frame`](Self::end_frame).
///
/// Widgets answer from what the frame before drew, so they take no pointer
/// input in the first frame they are drawn.
#[derive(Debug, Default)]
pub struct UiScene {
    pub(crate) hits: InteractionScene,
    /// The layers opened by a `UiModalBegin` that the modal arbiter ranks,
    /// with the id it gave them.
    pub(crate) ranked_modals: Vec<(usize, u32)>,
    open: bool,
}

impl UiScene {
    /// A scene nothing has been drawn on yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a frame, before its first `enter`. `input` is the surface's, in
    /// the space its layers are drawn in. A frame still open is ended first,
    /// without its layers.
    pub fn begin_frame(&mut self, input: &InputState) {
        self.end_frame(&[]);
        self.ranked_modals.clear();
        self.hits.begin_frame(input);
        self.open = true;
    }

    /// Whether a frame has begun and not ended.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// End the frame, after everything that draws on the surface. `layers`
    /// are the surface's ([`LayerStack::layers`](wgpu_gameui::LayerStack::layers)),
    /// before they are cleared.
    pub fn end_frame(&mut self, layers: &[Layer]) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        // Of the modals the arbiter ranks only the winner takes input, also
        // when another was drawn over it, so only the winner's layer blocks:
        // the lowest one, as modals nested in it share its input.
        let winner = crate::bindings::winning_modal();
        let mut winner_blocks = false;
        for (index, layer) in layers.iter().enumerate() {
            match layer.kind {
                LayerKind::Modal => {
                    let rank = self.ranked_modals.iter().find(|(at, _)| *at == index);
                    let blocks = match rank {
                        Some(&(_, id)) => {
                            id == winner && !std::mem::replace(&mut winner_blocks, true)
                        }
                        None => true,
                    };
                    if blocks {
                        self.hits.block_below(index, None);
                    }
                }
                LayerKind::Popup => self.hits.block_below(index, Some(layer.rect)),
                LayerKind::Tooltip => {}
            }
        }
        self.hits.end_frame(&[]);
    }
}
