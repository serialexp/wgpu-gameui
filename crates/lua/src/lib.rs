//! Immediate-mode Lua UI bindings and hot-reloading script host for
//! [`wgpu_gameui`].
//!
//! Exposes the `Ui*` drawing, layout, widget, icon, keycap, theme-token, and
//! movable-window API to sandboxed Lua scripts, plus a manifest-driven module
//! loader (`use("name")`) with compile-gated hot reload ([`host::UiHost`]).
//!
//! Game-specific bridges (input maps, screen stacks, settings schemas, editors)
//! stay in the host application and are registered alongside these bindings via
//! `UiHost`'s `register_extra` callback.

pub mod arc;
pub mod bindings;
pub mod button_tone;
pub mod hooks;
pub mod host;
pub mod sandbox;
pub mod scene;
pub mod script_set;
pub mod theme_tokens;

pub use bindings::{
    CtxGuard, FontCache, ImageState, UiStackCheckpoint, advance_frame_no, clamp_nine_slice_border,
    close_blur_layers, enter, is_draw_input_blocked, push_ui_checkpoint, register,
    reset_modal_arbiter_for_test, restore_ui_checkpoint, set_blur_layer_tracker,
    set_ignore_modal_arbiter, set_mod_draw_scope, set_scene, set_screen_handle, take_ui_sounds,
    with_tree_state,
};
pub use hooks::{HooksGuard, UiHostHooks, default_resolve_path, enter_hooks};
pub use host::{DEFAULT_POLL_INTERVAL, ExtraRegistrar, UiHost};
pub use sandbox::new_sandboxed_lua;
pub use scene::UiScene;
pub use script_set::{LoadedSet, ModuleSource};
