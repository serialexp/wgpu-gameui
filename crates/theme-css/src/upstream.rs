//! The Forge DS tokens as the upstream snapshot defines them: every custom
//! property the sheets `styles.css` imports declare, with the declaration
//! that wins in each scope.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::sheet::{self, Scope};

/// The sheet the DS generates from `tokens.json`. The web package replaces it
/// with the generated theme files; every other sheet is hand-written and
/// stays.
pub const GENERATED_SHEET: &str = "tokens.css";

/// The base themes the DS defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Base {
    Forge,
    Overlay,
}

impl Base {
    pub const ALL: [Base; 2] = [Base::Forge, Base::Overlay];

    /// The theme's `data-theme` slug.
    pub const fn slug(self) -> &'static str {
        match self {
            Base::Forge => "forge",
            Base::Overlay => "overlay",
        }
    }
}

/// One declaration and the sheet it is in.
#[derive(Clone, Debug, PartialEq)]
pub struct Declared {
    pub value: String,
    /// The sheet's path relative to the snapshot root (`tokens.css`,
    /// `tokens/overlay.css`).
    pub sheet: String,
}

impl Declared {
    /// Whether the declaration is in a hand-written sheet rather than the
    /// generated [`GENERATED_SHEET`].
    pub fn is_hand_written(&self) -> bool {
        self.sheet != GENERATED_SHEET
    }
}

/// A token's winning declaration in each scope that sets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Token {
    pub root: Option<Declared>,
    pub overlay: Option<Declared>,
    pub touch: Option<Declared>,
}

impl Token {
    /// The declaration a base theme sees: Overlay's own, else the root's.
    pub fn effective(&self, base: Base) -> Option<&Declared> {
        match base {
            Base::Forge => self.root.as_ref(),
            Base::Overlay => self.overlay.as_ref().or(self.root.as_ref()),
        }
    }
}

/// Every DS token, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Upstream {
    pub tokens: BTreeMap<String, Token>,
    /// The sheets `styles.css` imports, relative to the snapshot root, in
    /// import order.
    pub sheets: Vec<String>,
}

/// Why the snapshot could not be read.
#[derive(Debug)]
pub struct UpstreamError(pub String);

impl fmt::Display for UpstreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UpstreamError {}

impl Upstream {
    /// The snapshot in this repository (`forge/upstream`).
    pub fn snapshot_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forge/upstream")
    }

    /// Read the snapshot at `dir`: `styles.css`'s relative `@import`s, in
    /// order, so a later sheet's declaration wins as it does in the browser.
    pub fn load(dir: &Path) -> Result<Upstream, UpstreamError> {
        let read = |relative: &str| {
            std::fs::read_to_string(dir.join(relative))
                .map_err(|e| UpstreamError(format!("{relative}: {e}")))
        };
        let mut upstream = Upstream::default();
        for relative in imports(&read("styles.css")?) {
            let declarations = sheet::declarations(&read(&relative)?)
                .map_err(|e| UpstreamError(format!("{relative}: {e}")))?;
            upstream.sheets.push(relative.clone());
            for declaration in declarations {
                let token = upstream.tokens.entry(declaration.name).or_default();
                let slot = match declaration.scope {
                    Scope::Root => &mut token.root,
                    Scope::Overlay => &mut token.overlay,
                    Scope::Touch => &mut token.touch,
                };
                *slot = Some(Declared {
                    value: declaration.value,
                    sheet: relative.clone(),
                });
            }
        }
        Ok(upstream)
    }

    /// The degrees a `var(--hue-*)` stands for in the root scope.
    pub fn hue(&self, name: &str) -> Option<f32> {
        self.tokens
            .get(name)?
            .root
            .as_ref()?
            .value
            .trim()
            .parse()
            .ok()
    }
}

/// The sheets a stylesheet imports by relative path (`@import "./x.css";`), in
/// order. `url(...)` imports (vendor fonts, Google Fonts) define no tokens and
/// are not followed.
fn imports(css: &str) -> Vec<String> {
    css.lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("@import")?.trim_start();
            let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            let rest = &rest[1..];
            let path = &rest[..rest.find(quote)?];
            Some(path.strip_prefix("./").unwrap_or(path).to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_are_the_quoted_relative_ones_in_order() {
        let css = "@import \"./tokens.css\"; /* generated */\n\
                   @import url(\"https://fonts.example/x.css\");\n\
                   @import './tokens/overlay.css';\n";
        assert_eq!(imports(css), ["tokens.css", "tokens/overlay.css"]);
    }

    #[test]
    fn the_snapshot_reads_with_overlay_falling_back_to_the_root() {
        let upstream = Upstream::load(&Upstream::snapshot_dir()).unwrap();
        let accent = &upstream.tokens["--accent"];
        assert_eq!(
            accent.effective(Base::Forge).unwrap().value,
            "oklch(0.74 0.11 200)"
        );
        assert_eq!(accent.effective(Base::Overlay).unwrap().value, "#ede6d8");
        let port = &upstream.tokens["--port-float"];
        assert_eq!(port.effective(Base::Overlay), port.root.as_ref());
        // overlay.css comes after tokens.css, so its restatement wins.
        let tick = upstream.tokens["--accent-tick"]
            .effective(Base::Overlay)
            .unwrap();
        assert_eq!(tick.sheet, "tokens/overlay.css");
        assert!(tick.is_hand_written());
        assert_eq!(
            upstream.tokens["--switch-w"].touch.as_ref().unwrap().value,
            "51px"
        );
        assert_eq!(upstream.hue("--hue-accent"), Some(200.0));
        assert_eq!(
            upstream.sheets.first().map(String::as_str),
            Some("tokens.css")
        );
        assert_eq!(
            upstream.sheets.last().map(String::as_str),
            Some("tokens/overlay.css")
        );
        assert!(
            upstream.tokens.len() > 400,
            "{} tokens",
            upstream.tokens.len()
        );
    }
}
