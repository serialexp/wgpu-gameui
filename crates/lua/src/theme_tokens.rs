//! `UiThemeColor` / `UiThemeValue`: a Lua UI's view of the active [`Theme`].
//!
//! A HUD script asks for a colour or size by its preset name (`"panel"`,
//! `"ink.caption"`, `"list_row_height"`, `"text_size.meta"`, …, the names
//! [`StyleKey::name`] gives) instead of writing the value down, so the game's
//! one [`Theme`] is the only place a colour lives.

use std::collections::HashMap;
use std::rc::Rc;

use mlua::prelude::*;
use wgpu_gameui::{StyleKey, StyleValue, Theme};

/// Every built-in token of a theme by its preset name: one hash lookup per
/// call instead of a scan of every [`StyleKey`].
pub struct ThemeTokens(HashMap<&'static str, StyleValue>);

impl ThemeTokens {
    /// Every built-in token `theme` holds.
    pub fn of(theme: &Theme) -> Self {
        Self(
            StyleKey::builtin()
                .filter_map(|key| Some((key.name(), theme.get(key)?)))
                .collect(),
        )
    }

    /// The colour called `name`, or an error naming it.
    pub fn color(&self, name: &str) -> LuaResult<[f32; 4]> {
        self.0
            .get(name)
            .and_then(|value| value.as_color())
            .ok_or_else(|| {
                LuaError::RuntimeError(format!("UiThemeColor: no theme colour '{name}'"))
            })
    }

    /// The size called `name`, or an error naming it.
    pub fn scalar(&self, name: &str) -> LuaResult<f32> {
        self.0
            .get(name)
            .and_then(|value| value.as_scalar())
            .ok_or_else(|| LuaError::RuntimeError(format!("UiThemeValue: no theme size '{name}'")))
    }
}

/// Register `UiThemeColor` and `UiThemeValue` over `theme`'s tokens.
///
/// - `UiThemeColor(name, [alpha]) -> r, g, b, a`: the colour, its alpha scaled
///   by `alpha` (default 1), so `UiColor(UiThemeColor("text"))` tints with it.
/// - `UiThemeValue(name) -> number`: the size.
///
/// An unknown name, or a size asked for as a colour (or the reverse), is a Lua
/// error: a misspelt token fails loudly instead of drawing some fallback. The
/// lookups need no frame context, so a script may resolve its tokens once at
/// load time.
pub fn register_theme_tokens(lua: &Lua, theme: &Theme) -> LuaResult<()> {
    let tokens = Rc::new(ThemeTokens::of(theme));
    let globals = lua.globals();
    let colors = Rc::clone(&tokens);
    globals.set(
        "UiThemeColor",
        lua.create_function(move |_, (name, alpha): (String, Option<f32>)| {
            let [r, g, b, a] = colors.color(&name)?;
            Ok((r, g, b, a * alpha.unwrap_or(1.0)))
        })?,
    )?;
    globals.set(
        "UiThemeValue",
        lua.create_function(move |_, name: String| tokens.scalar(&name))?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu_gameui::Ink;

    fn lua_with(theme: &Theme) -> Lua {
        let lua = Lua::new();
        register_theme_tokens(&lua, theme).unwrap();
        lua
    }

    #[test]
    fn colours_come_from_the_theme_with_their_alpha_scaled() {
        let theme = Theme::overlay();
        let lua = lua_with(&theme);
        let panel: (f32, f32, f32, f32) = lua.load("return UiThemeColor('panel')").eval().unwrap();
        assert_eq!([panel.0, panel.1, panel.2, panel.3], theme.panel);
        let half: (f32, f32, f32, f32) = lua
            .load("return UiThemeColor('accent', 0.5)")
            .eval()
            .unwrap();
        assert_eq!(half.3, theme.accent[3] * 0.5);
        let caption: (f32, f32, f32, f32) = lua
            .load("return UiThemeColor('ink.caption')")
            .eval()
            .unwrap();
        let want = theme
            .get(StyleKey::Ink(Ink::Caption))
            .and_then(StyleValue::as_color)
            .unwrap();
        assert_eq!([caption.0, caption.1, caption.2, caption.3], want);
    }

    #[test]
    fn sizes_come_from_the_theme() {
        let theme = Theme::overlay();
        let lua = lua_with(&theme);
        let row: f32 = lua
            .load("return UiThemeValue('list_row_height')")
            .eval()
            .unwrap();
        assert_eq!(row, theme.list_row_height);
        let caption: f32 = lua
            .load("return UiThemeValue('text_size.caption')")
            .eval()
            .unwrap();
        assert_eq!(caption, theme.text_sizes[0]);
    }

    #[test]
    fn unknown_or_mistyped_names_are_errors() {
        let lua = lua_with(&Theme::overlay());
        for src in [
            "UiThemeColor('pannel')",
            "UiThemeColor('font_size')",
            "UiThemeValue('panel')",
            "UiThemeValue('nope')",
        ] {
            let err = lua.load(src).exec().unwrap_err().to_string();
            assert!(err.contains("no theme"), "{src}: {err}");
        }
    }

    #[test]
    fn each_vm_reads_its_own_theme() {
        let amber = Theme::overlay_with_accent([0.94, 0.725, 0.333, 1.0]);
        let bone = Theme::overlay();
        let a: f32 = lua_with(&amber)
            .load("return select(3, UiThemeColor('accent'))")
            .eval()
            .unwrap();
        let b: f32 = lua_with(&bone)
            .load("return select(3, UiThemeColor('accent'))")
            .eval()
            .unwrap();
        assert_eq!(a, amber.accent[2]);
        assert_eq!(b, bone.accent[2]);
        assert_ne!(a, b);
    }
}
