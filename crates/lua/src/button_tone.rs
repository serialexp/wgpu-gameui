//! The `tone` argument of `UiTextButton(text, [w], [h], [tone])`.
//!
//! A HUD key takes the theme's key materials by name rather than being tinted:
//! `UiColor` multiplies everything a widget draws, so a tinted key loses the
//! theme's face, edge and sheen together.

use mlua::prelude::*;
use wgpu_gameui::Tone;

/// The key material `tone` names, and whether the key is held down. A
/// latched key is a toggle that is on: the theme's latch face, kept pressed.
/// An unknown name is a script error, not a silent default.
pub fn button_tone(name: Option<&str>) -> LuaResult<(Tone, bool)> {
    Ok(match name {
        None | Some("default") => (Tone::Default, false),
        Some("accent") => (Tone::Accent, false),
        Some("danger") => (Tone::Danger, false),
        Some("ghost") => (Tone::Ghost, false),
        Some("latched") => (Tone::Latch, true),
        Some(other) => {
            return Err(LuaError::RuntimeError(format!(
                "UiTextButton: unknown tone '{other}' (expected default, accent, danger, ghost or latched)"
            )));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_maps_to_its_material() {
        assert!(matches!(button_tone(None).unwrap(), (Tone::Default, false)));
        assert!(matches!(
            button_tone(Some("default")).unwrap(),
            (Tone::Default, false)
        ));
        assert!(matches!(
            button_tone(Some("accent")).unwrap(),
            (Tone::Accent, false)
        ));
        assert!(matches!(
            button_tone(Some("danger")).unwrap(),
            (Tone::Danger, false)
        ));
        assert!(matches!(
            button_tone(Some("ghost")).unwrap(),
            (Tone::Ghost, false)
        ));
        assert!(matches!(
            button_tone(Some("latched")).unwrap(),
            (Tone::Latch, true)
        ));
    }

    #[test]
    fn an_unknown_name_is_an_error_naming_it() {
        let err = button_tone(Some("shiny")).unwrap_err().to_string();
        assert!(err.contains("unknown tone 'shiny'"), "{err}");
    }
}
