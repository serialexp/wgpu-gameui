//! Icon and keycap bindings: `UiIcon(name, w, h)`, `UiKeycap(label) -> w, h`,
//! and `UiKeycapSize(label) -> w, h`.

use std::cell::RefCell;
use std::collections::HashSet;

use mlua::prelude::*;
use wgpu_gameui::{KeyPrompt, PhosphorIcon, StyleResolver};

use super::{theme_of, ui_of, with_ctx};

thread_local! {
    /// Icon names already reported as unknown. A HUD draws every frame, so a
    /// typo'd name would otherwise log at the frame rate.
    static WARNED_ICONS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn warn_unknown_icon(name: &str) {
    let first = WARNED_ICONS.with(|s| s.borrow_mut().insert(name.to_string()));
    if first {
        log::warn!("UiIcon: unknown icon '{name}', nothing drawn");
    }
}

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    g.set(
        "UiIcon",
        lua.create_function(|_, (name, w, h): (String, f32, f32)| {
            with_ctx((), |ctx| {
                match PhosphorIcon::from_name(&name).and_then(|i| i.glyph()) {
                    Some(glyph) => ui_of(ctx).vector_icon(glyph, w, h),
                    None => warn_unknown_icon(&name),
                }
            });
            Ok(())
        })?,
    )?;

    g.set(
        "UiKeycap",
        lua.create_function(|lua, label: String| {
            Ok(with_ctx((0.0, 0.0), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = ui_of(ctx);
                let prompt = KeyPrompt::new(&label);
                let w = prompt.width(ui.list(), &style);
                let h = KeyPrompt::height(&style);
                let world = ui.place_rect(w, h);
                let local = ui
                    .list()
                    .current_transform()
                    .inverse()
                    .transform_rect_aabb(world);
                prompt.draw(ui.list(), &style, local.x, local.y);
                (w, h)
            }))
        })?,
    )?;

    g.set(
        "UiKeycapSize",
        lua.create_function(|lua, label: String| {
            Ok(with_ctx((0.0, 0.0), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let w = KeyPrompt::new(&label).width(ui_of(ctx).list(), &style);
                (w, KeyPrompt::height(&style))
            }))
        })?,
    )?;

    Ok(())
}
