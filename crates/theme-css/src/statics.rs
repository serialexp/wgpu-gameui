//! The DS's hand-written token sheets, rewritten for the web package. See
//! `docs/design/forge-web.md`, "Cascade".
//!
//! Upstream, `tokens.css` (generated from `tokens.json`) and a dozen
//! hand-written sheets declare the tokens. The package replaces `tokens.css`
//! with the generated theme files and keeps what the hand sheets add, with
//! three changes:
//!
//! - A token a generated theme sets is removed from the hand sheets in that
//!   scope, so the sheet's copy never competes with the theme's.
//! - Each scope moves into its cascade layer ([`LAYER_ORDER`]), and its
//!   selector widens so a scoped theme root (`ThemeRoot`) recomputes it:
//!   `:root` becomes `:where(:root), [data-theme]`, Overlay's
//!   `[data-theme="overlay"]` becomes `[data-theme-base="overlay"]` (so a
//!   theme built on Overlay keeps its live derivations), and touch density
//!   also reaches the theme roots below it.
//! - With no `data-density` at the root, `@media (pointer: coarse)` turns
//!   touch density on (`setDensity("auto")`).
//!
//! The global resets of [`GLOBAL_SHEET`] go to a separate, opt-in sheet. Any
//! other rule must be a `.forge-*` utility; anything else upstream adds is an
//! error, so a refresh forces a decision instead of shipping something
//! unexamined.

use std::fmt::{self, Write as _};
use std::path::Path;

use crate::generate::{LAYER_ORDER, package_dir};
use crate::map::TokenMap;
use crate::sheet::{self, Rule, Scope};
use crate::upstream::{Base, GENERATED_SHEET, Upstream};

/// The upstream sheet of global element resets (`html`, `body`, `a`, `*`).
pub const GLOBAL_SHEET: &str = "tokens/base.css";

/// Static rules for every density-scoped theme root below a touch root, and
/// for a root left to `auto`.
const TOUCH_SELECTOR: &str =
    "[data-density=\"touch\"],\n[data-density=\"touch\"] [data-theme]:not([data-density])";
const AUTO_TOUCH_SELECTOR: &str =
    ":root:not([data-density]),\n:root:not([data-density]) [data-theme]:not([data-density])";

/// The rewritten sheets.
#[derive(Clone, Debug, PartialEq)]
pub struct Statics {
    /// `styles/tokens.css`: keyframes, utilities and the static and derived
    /// tokens of every scope. Every page using the package loads it.
    pub tokens: String,
    /// `styles/base.css`: the DS's global resets, for an app that wants them.
    pub base: String,
}

impl Statics {
    /// Where the package keeps `tokens` and `base`.
    pub fn paths() -> [std::path::PathBuf; 2] {
        let dir = package_dir().join("styles");
        [dir.join("tokens.css"), dir.join("base.css")]
    }
}

/// Why the sheets could not be rewritten.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticsError(pub String);

impl fmt::Display for StaticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StaticsError {}

/// Read the hand sheets of the snapshot at `dir` and rewrite them.
pub fn statics(map: &TokenMap, upstream: &Upstream, dir: &Path) -> Result<Statics, StaticsError> {
    let mut sheets = Vec::new();
    for relative in &upstream.sheets {
        if relative == GENERATED_SHEET {
            continue;
        }
        let text = std::fs::read_to_string(dir.join(relative))
            .map_err(|e| StaticsError(format!("{relative}: {e}")))?;
        sheets.push((relative.as_str(), text));
    }
    let sheets: Vec<(&str, &str)> = sheets.iter().map(|(n, t)| (*n, t.as_str())).collect();
    build(map, &sheets)
}

/// Declarations in source order; a repeated property keeps its first place
/// and takes the later value, as the browser would resolve it.
#[derive(Default)]
struct Block(Vec<(String, String)>);

impl Block {
    fn set(&mut self, name: String, value: String) {
        match self.0.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = value,
            None => self.0.push((name, value)),
        }
    }

    fn write(&self, out: &mut String, selector: &str) {
        let _ = writeln!(out, "{selector} {{");
        for (name, value) in &self.0 {
            let _ = writeln!(out, "  {name}: {value};");
        }
        out.push_str("}\n");
    }
}

/// Rewrite `sheets` (path relative to the snapshot root, text), in import
/// order, leaving out the tokens `map` generates.
pub fn build(map: &TokenMap, sheets: &[(&str, &str)]) -> Result<Statics, StaticsError> {
    let mut keyframes = Vec::new();
    let mut root = Block::default();
    let mut overlay = Block::default();
    let mut touch = Block::default();
    let mut utilities = Vec::new();
    let mut globals = Vec::new();
    for &(relative, text) in sheets {
        let fail = |message: String| StaticsError(format!("{relative}: {message}"));
        for rule in sheet::rules(text).map_err(|e| fail(e.to_string()))? {
            let (prelude, body) = match rule {
                Rule::Statement(statement) => {
                    // Google Fonts and the vendored Phosphor sheets: the
                    // package ships its own font and icon entry points.
                    if statement.starts_with("@import url(") {
                        continue;
                    }
                    return Err(fail(format!("unexpected statement {statement:?}")));
                }
                Rule::Block { prelude, body } => (prelude, body),
            };
            if prelude.starts_with("@keyframes") {
                keyframes.push(format!("{prelude} {{ {} }}", collapse(&body)));
                continue;
            }
            if prelude.starts_with('@') {
                return Err(fail(format!("unexpected block {prelude:?}")));
            }
            let items = sheet::items(&body).map_err(|e| fail(e.to_string()))?;
            let Some(scope) = Scope::of_selector(&prelude) else {
                let selector = collapse(&prelude);
                if let Some((name, _)) = items.iter().find(|(n, _)| n.starts_with("--")) {
                    return Err(fail(format!("{name} is declared under {selector:?}")));
                }
                let is_utility = selector
                    .split(',')
                    .all(|part| part.trim().starts_with(".forge-"));
                if is_utility {
                    utilities.push((selector, items));
                } else if relative == GLOBAL_SHEET {
                    globals.push((selector, items));
                } else {
                    return Err(fail(format!(
                        "{selector:?} is neither a `.forge-*` utility nor in {GLOBAL_SHEET}"
                    )));
                }
                continue;
            };
            let (block, base) = match scope {
                Scope::Root => (&mut root, Some(Base::Forge)),
                Scope::Overlay => (&mut overlay, Some(Base::Overlay)),
                // Touch sizes are not themed: every declaration stays.
                Scope::Touch => (&mut touch, None),
            };
            for (name, value) in items {
                if !name.starts_with("--") {
                    return Err(fail(format!("{name} in the token rule {prelude:?}")));
                }
                if let Some(base) = base {
                    let entry = map.tokens.get(&name).ok_or_else(|| {
                        fail(format!("{name} has no disposition in the token map"))
                    })?;
                    if entry.disposition(base).is_generated() {
                        continue;
                    }
                }
                block.set(name, value);
            }
        }
    }

    let header = |what: &str| {
        format!(
            "/* {what}, generated by gameui-theme-css from forge/upstream. Do not edit. */\n\
             {LAYER_ORDER}\n"
        )
    };
    let mut tokens = header("The Forge DS's static and derived tokens");
    for frames in &keyframes {
        let _ = writeln!(tokens, "{frames}");
    }
    tokens.push_str("@layer forge.static {\n");
    root.write(&mut tokens, ":where(:root),\n[data-theme]");
    for (selector, items) in &utilities {
        Block(items.clone()).write(&mut tokens, selector);
    }
    tokens.push_str("}\n@layer forge.overlay {\n");
    overlay.write(&mut tokens, "[data-theme-base=\"overlay\"]");
    tokens.push_str("}\n@layer forge.density {\n");
    touch.write(&mut tokens, TOUCH_SELECTOR);
    tokens.push_str("@media (pointer: coarse) {\n");
    touch.write(&mut tokens, AUTO_TOUCH_SELECTOR);
    tokens.push_str("}\n}\n");

    let mut base = header("The Forge DS's global resets (opt-in)");
    base.push_str("@layer forge.base {\n");
    for (selector, items) in &globals {
        Block(items.clone()).write(&mut base, selector);
    }
    base.push_str("}\n");
    Ok(Statics { tokens, base })
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::{items, rules};

    fn repository() -> (TokenMap, Upstream) {
        let upstream = Upstream::load(&Upstream::snapshot_dir()).unwrap();
        let map = TokenMap::parse(&std::fs::read_to_string(TokenMap::repository_path()).unwrap())
            .unwrap();
        (map, upstream)
    }

    /// The declarations of the style rule `selector` inside `@layer layer`.
    fn rule(css: &str, layer: &str, selector: &str) -> Vec<(String, String)> {
        let find = |rules: Vec<Rule>, prelude: &str| {
            rules.into_iter().find_map(|r| match r {
                Rule::Block { prelude: p, body } if p == prelude => Some(body),
                _ => None,
            })
        };
        let layer = find(rules(css).unwrap(), &format!("@layer {layer}"))
            .unwrap_or_else(|| panic!("no layer {layer}"));
        let body =
            find(rules(&layer).unwrap(), selector).unwrap_or_else(|| panic!("no rule {selector}"));
        items(&body).unwrap()
    }

    fn has(items: &[(String, String)], name: &str) -> Option<String> {
        items
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    #[test]
    fn the_checked_in_static_sheets_are_current() {
        let (map, upstream) = repository();
        let built = statics(&map, &upstream, &Upstream::snapshot_dir()).unwrap();
        for (path, css) in Statics::paths().iter().zip([&built.tokens, &built.base]) {
            let on_disk = std::fs::read_to_string(path).unwrap_or_default();
            assert!(
                *css == on_disk,
                "{} is stale: run `cargo run -p gameui-theme-css -- --write-checked-in`",
                path.display()
            );
        }
    }

    #[test]
    fn generated_tokens_leave_and_live_ones_stay_in_their_layers() {
        let (map, upstream) = repository();
        let built = statics(&map, &upstream, &Upstream::snapshot_dir()).unwrap();
        let css = &built.tokens;

        let root = rule(css, "forge.static", ":where(:root),\n[data-theme]");
        assert_eq!(
            has(&root, "--focus-ring").as_deref(),
            Some("1px solid var(--accent)")
        );
        assert!(has(&root, "--cursor-default").is_some(), "static");
        assert!(has(&root, "--motion-spin").is_some(), "static");
        assert_eq!(has(&root, "--pad-well"), None, "a generated length");
        assert_eq!(has(&root, "--surface-menubar"), None, "a generated family");
        for (name, _) in &root {
            assert!(
                !map.tokens[name].disposition(Base::Forge).is_generated(),
                "{name}"
            );
        }

        let overlay = rule(css, "forge.overlay", "[data-theme-base=\"overlay\"]");
        assert_eq!(has(&overlay, "--glass-a").as_deref(), Some("0.86"));
        assert_eq!(
            has(&overlay, "--accent-tick").as_deref(),
            Some("color-mix(in oklab, var(--accent), white 12%)")
        );
        assert_eq!(
            has(&overlay, "--text-body"),
            None,
            "Overlay's generated size"
        );
        assert_eq!(
            has(&overlay, "--kbd-face"),
            None,
            "Overlay's generated keycap"
        );
        for (name, _) in &overlay {
            assert!(
                !map.tokens[name].disposition(Base::Overlay).is_generated(),
                "{name}"
            );
        }

        let touch = rule(css, "forge.density", TOUCH_SELECTOR);
        assert_eq!(has(&touch, "--switch-w").as_deref(), Some("51px"));
        assert_eq!(has(&touch, "--stepper").as_deref(), Some("none"));
        assert!(css.contains(&format!(
            "@media (pointer: coarse) {{\n{AUTO_TOUCH_SELECTOR} {{"
        )));

        assert!(css.contains("@keyframes forge-spin { to { transform: rotate(360deg); } }"));
        let selection = rule(css, "forge.static", ".forge-code-input::selection");
        assert_eq!(has(&selection, "color").as_deref(), Some("transparent"));
        assert!(!css.contains("googleapis"), "font imports are dropped");

        let globals = rule(&built.base, "forge.base", "html, body");
        assert_eq!(has(&globals, "margin").as_deref(), Some("0"));
        assert!(!css.contains("html, body"), "resets are opt-in");
        assert_eq!(
            rule(css, "forge.static", ".forge-noscrollbar::-webkit-scrollbar").len(),
            3
        );
    }

    #[test]
    fn unknown_rules_are_errors() {
        let map = TokenMap::default();
        let one = |sheet: &str, css: &str| build(&map, &[(sheet, css)]);
        assert!(one("tokens/x.css", ".card { color: red; }").is_err());
        assert!(one("tokens/x.css", "@media (x) { a { b: c } }").is_err());
        assert!(one("tokens/x.css", "@import \"./y.css\";").is_err());
        assert!(one("tokens/x.css", ":root { --unmapped: 1px; }").is_err());
        assert!(one("tokens/x.css", ":root { color: red; }").is_err());
        assert!(one(GLOBAL_SHEET, "a { color: red; }").is_ok());
        assert!(one("tokens/x.css", ".forge-a, .forge-b { color: red; }").is_ok());
        assert!(one("tokens/x.css", "@import url(\"a.css\");").is_ok());
        // Touch declarations need no map entry: they are never generated.
        let built = one("tokens/x.css", "[data-density=\"touch\"] { --hit: 44px; }").unwrap();
        assert_eq!(built.tokens.matches("--hit: 44px;").count(), 2);
    }
}
