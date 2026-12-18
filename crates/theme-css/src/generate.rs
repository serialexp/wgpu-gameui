//! Write a theme's CSS: every generated token of the token map, with its
//! value for that theme. See `docs/design/forge-web.md`, "Themes".

use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};

use wgpu_gameui::{ColorFamily, StyleValue, Theme, ThemePreset, ThemeSeeds};

use crate::map::{Disposition, FontRole, LengthScale, Source, TokenMap};
use crate::upstream::{Base, Declared, Upstream};
use crate::value::{Unit, Value, format_number};

/// What to generate.
#[derive(Clone, Debug)]
pub enum ThemeInput {
    /// One of the DS's own themes, from `Theme::forge()` / `Theme::overlay()`.
    Builtin(Base),
    /// A preset over Forge, bound to `[data-theme="<slug>"]`.
    Preset {
        slug: String,
        preset: Box<ThemePreset>,
    },
}

/// Why a theme could not be generated.
#[derive(Clone, Debug, PartialEq)]
pub struct GenerateError(pub String);

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GenerateError {}

fn error(message: impl Into<String>) -> GenerateError {
    GenerateError(message.into())
}

/// The cascade layers every generated sheet declares, lowest first. Declaring
/// the whole order at the top of each file fixes it whichever file loads
/// first, so a theme's tokens beat the static sheet's, Overlay's live
/// derivations beat both, and touch density beats everything, whatever the
/// import order; an app's own unlayered rules (Overlay's `--accent` lever)
/// beat all of them. See `docs/design/forge-web.md`, "Cascade".
pub const LAYER_ORDER: &str =
    "@layer forge.base, forge.static, forge.theme, forge.overlay, forge.density;";

/// The web package, which holds the generated sheets (`themes/`, `styles/`).
pub fn package_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/packages/forge-solid")
}

/// Where the package keeps the generated built-in themes.
pub fn builtin_dir() -> PathBuf {
    package_dir().join("themes")
}

/// The repository's theme presets (`presets/*.toml`), which the web gallery
/// offers beside Forge and Overlay.
pub fn presets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../presets")
}

/// Where the web gallery keeps the generated sheets of those presets.
pub fn gallery_themes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/gallery/src/themes")
}

/// Every repository preset's sheet for the web gallery, `(path, css)` in
/// file order. Each binds `[data-theme="<file stem>"]` and is written as
/// `<file stem>.css`.
pub fn gallery_presets(
    map: &TokenMap,
    upstream: &Upstream,
) -> Result<Vec<(PathBuf, String)>, GenerateError> {
    let dir = presets_dir();
    let entries = std::fs::read_dir(&dir).map_err(|e| error(format!("{}: {e}", dir.display())))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| error(format!("{}: {e}", dir.display())))?
            .path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            files.push(path);
        }
    }
    files.sort();
    let mut sheets = Vec::with_capacity(files.len());
    for path in files {
        let slug = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| error(format!("{}: no file name", path.display())))?
            .to_owned();
        let text = std::fs::read_to_string(&path)
            .map_err(|e| error(format!("{}: {e}", path.display())))?;
        let preset =
            ThemePreset::from_toml(&text).map_err(|e| error(format!("{}: {e}", path.display())))?;
        let css = generate(
            map,
            upstream,
            &ThemeInput::Preset {
                slug: slug.clone(),
                preset: Box::new(preset),
            },
        )?;
        sheets.push((gallery_themes_dir().join(format!("{slug}.css")), css));
    }
    Ok(sheets)
}

/// Whether `slug` can name a preset theme: lowercase letters, digits and
/// hyphens, starting with a letter, and not a built-in theme's name.
pub fn valid_slug(slug: &str) -> bool {
    let mut chars = slug.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && Base::ALL.iter().all(|b| b.slug() != slug)
}

/// The CSS for `input`.
pub fn generate(
    map: &TokenMap,
    upstream: &Upstream,
    input: &ThemeInput,
) -> Result<String, GenerateError> {
    let (base, theme, seeds, selector, label) = match input {
        ThemeInput::Builtin(Base::Forge) => (
            Base::Forge,
            Theme::forge(),
            ThemeSeeds::default(),
            ":where(:root), [data-theme=\"forge\"]".to_owned(),
            "the Forge theme".to_owned(),
        ),
        ThemeInput::Builtin(Base::Overlay) => (
            Base::Overlay,
            Theme::overlay(),
            ThemeSeeds::default(),
            "[data-theme=\"overlay\"]".to_owned(),
            "the Overlay theme".to_owned(),
        ),
        ThemeInput::Preset { slug, preset } => {
            if !valid_slug(slug) {
                return Err(error(format!(
                    "{slug:?} can't name a theme: use lowercase letters, digits and hyphens, \
                     and not forge or overlay"
                )));
            }
            (
                Base::Forge,
                preset.resolve(),
                preset.seeds.clone(),
                format!("[data-theme=\"{slug}\"]"),
                format!("the preset {:?}", preset.name),
            )
        }
    };
    let hue = |name: &str| upstream.hue(name);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "/* {label}, generated by gameui-theme-css from forge/token-map.toml. Do not edit. */"
    );
    let _ = writeln!(out, "{LAYER_ORDER}");
    let _ = writeln!(out, "@layer forge.theme {{");
    let _ = writeln!(out, "{selector} {{");
    for (name, token) in &upstream.tokens {
        let Some(declared) = token.effective(base) else {
            continue;
        };
        let entry = map
            .tokens
            .get(name)
            .ok_or_else(|| error(format!("{name} has no disposition in the token map")))?;
        let disposition = entry.disposition(base);
        if !disposition.is_generated() {
            continue;
        }
        let value = render(disposition, declared, &theme, &seeds, &hue)
            .map_err(|e| error(format!("{name}: {e}")))?;
        let _ = writeln!(out, "  {name}: {value};");
    }
    out.push_str("}\n}\n");
    Ok(out)
}

fn render(
    disposition: &Disposition,
    declared: &Declared,
    theme: &Theme,
    seeds: &ThemeSeeds,
    hue: &dyn Fn(&str) -> Option<f32>,
) -> Result<String, String> {
    let parse = || Value::parse(&declared.value, hue).map_err(|e| e.to_string());
    match disposition {
        Disposition::Preserve => Ok(declared.value.clone()),
        Disposition::Length(scale) => {
            let mut value = parse()?;
            value.map_lengths(|length, unit| match (unit, scale) {
                (Unit::Px, LengthScale::Density) => seeds.scale_density(length),
                (Unit::Px, LengthScale::Text) => seeds.scale_text(length),
                (Unit::Px, LengthScale::Radius) => seeds.scale_radius(length),
                _ => length,
            });
            Ok(value.to_string())
        }
        Disposition::Family(family) => {
            let mut value = parse()?;
            let text = *family == ColorFamily::Ink;
            value.map_colors(|color| match ColorFamily::classify(color, text) {
                Some(_) => seeds.seed_family(*family, color),
                None => color,
            });
            Ok(value.to_string())
        }
        Disposition::Rust(sources) => render_rust(sources, declared, theme, seeds, hue),
        Disposition::Derived | Disposition::Static => {
            Err("derived and static tokens are not generated".into())
        }
    }
}

fn render_rust(
    sources: &[Source],
    declared: &Declared,
    theme: &Theme,
    seeds: &ThemeSeeds,
    hue: &dyn Fn(&str) -> Option<f32>,
) -> Result<String, String> {
    match *sources {
        [Source::Hue(family)] => {
            let ds: f32 = declared
                .value
                .parse()
                .map_err(|_| format!("{:?} is not a hue", declared.value))?;
            return Ok(format_number(
                ds + seeds.color(family).hue - family.forge_hue(),
            ));
        }
        [Source::Font(role)] => {
            let named = match role {
                FontRole::Sans => &seeds.sans_font,
                FontRole::Mono => &seeds.mono_font,
            };
            return Ok(match named {
                Some(family) => format!("{}, {}", css_string(family), declared.value),
                None => declared.value.clone(),
            });
        }
        _ => {}
    }
    let mut colors = Vec::new();
    let mut lengths = Vec::new();
    for source in sources {
        match *source {
            Source::Keep => colors.push(None),
            Source::Key(key) => match theme.get(key) {
                Some(StyleValue::Color(color)) => colors.push(Some(color)),
                Some(StyleValue::Scalar(length)) => lengths.push(length),
                None => return Err(format!("{} has no value", key.name())),
            },
            Source::Hue(_) | Source::Font(_) => {
                return Err("a hue or font source must be the only one".into());
            }
        }
    }
    let mut value = Value::parse(&declared.value, hue).map_err(|e| e.to_string())?;
    let mut colors = colors.into_iter();
    value.map_colors(|ds| colors.next().flatten().unwrap_or(ds));
    let mut lengths = lengths.into_iter();
    value.map_lengths(|ds, _| lengths.next().unwrap_or(ds));
    Ok(value.to_string())
}

/// `text` as a single-quoted CSS string.
fn css_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('\'');
    for c in text.chars() {
        if matches!(c, '\'' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('\'');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu_gameui::StyleKey;

    fn repository() -> (TokenMap, Upstream) {
        let upstream = Upstream::load(&Upstream::snapshot_dir()).unwrap();
        let map = TokenMap::parse(&std::fs::read_to_string(TokenMap::repository_path()).unwrap())
            .unwrap();
        (map, upstream)
    }

    /// The `--name: value` declarations of a generated theme: its one style
    /// rule, inside its `forge.theme` layer.
    fn declarations(css: &str) -> std::collections::BTreeMap<String, String> {
        use crate::sheet::{Rule, items, rules};
        let top = rules(css).unwrap();
        assert_eq!(
            top[0],
            Rule::Statement(LAYER_ORDER.trim_end_matches(';').into())
        );
        let Rule::Block { prelude, body } = &top[1] else {
            panic!("no layer block in {css}");
        };
        assert_eq!(prelude, "@layer forge.theme");
        let [Rule::Block { body, .. }] = &rules(body).unwrap()[..] else {
            panic!("the theme layer holds one rule");
        };
        items(body).unwrap().into_iter().collect()
    }

    #[test]
    fn the_checked_in_builtin_themes_are_current() {
        let (map, upstream) = repository();
        for base in Base::ALL {
            let css = generate(&map, &upstream, &ThemeInput::Builtin(base)).unwrap();
            let path = builtin_dir().join(format!("{}.css", base.slug()));
            let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                css == on_disk,
                "{} is stale: run `cargo run -p gameui-theme-css -- --write-checked-in`",
                path.display()
            );
        }
    }

    #[test]
    fn the_gallery_preset_themes_are_current() {
        let (map, upstream) = repository();
        let sheets = gallery_presets(&map, &upstream).unwrap();
        assert!(
            !sheets.is_empty(),
            "presets/ holds at least aldermoor-hearth"
        );
        for (path, css) in &sheets {
            let on_disk = std::fs::read_to_string(path).unwrap_or_default();
            assert!(
                *css == on_disk,
                "{} is stale: run `cargo run -p gameui-theme-css -- --write-checked-in`",
                path.display()
            );
        }
        // No sheet outlives its preset.
        let mut expected: Vec<_> = sheets.iter().map(|(path, _)| path.clone()).collect();
        expected.sort();
        let mut found: Vec<_> = std::fs::read_dir(gallery_themes_dir())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        found.sort();
        assert_eq!(
            found, expected,
            "web/gallery/src/themes/ holds a sheet per preset, no more"
        );
    }

    #[test]
    fn forge_writes_the_ds_values_and_leaves_the_sheets_their_tokens() {
        let (map, upstream) = repository();
        let css = generate(&map, &upstream, &ThemeInput::Builtin(Base::Forge)).unwrap();
        assert!(css.contains(":where(:root), [data-theme=\"forge\"] {"));
        let tokens = declarations(&css);
        assert_eq!(tokens["--accent"], "oklch(0.74 0.11 200)");
        assert_eq!(tokens["--port-float"], "oklch(0.72 0.01 240)");
        assert_eq!(tokens["--pad-well"], "5px 7px");
        assert_eq!(tokens["--hue-accent"], "200");
        // Allowlisted drift: Rust's accent key inset is white 0.18.
        assert_eq!(
            tokens["--accent-key-inset"],
            "inset 0 1px 0 rgb(255 255 255 / 0.18)"
        );
        for absent in [
            "--cursor-default",
            "--focus-ring",
            "--glass-a",
            "--motion-spin",
        ] {
            assert!(!tokens.contains_key(absent), "{absent} is not generated");
        }
    }

    #[test]
    fn overlay_writes_its_own_values_and_leaves_the_accent_family_live() {
        let (map, upstream) = repository();
        let css = generate(&map, &upstream, &ThemeInput::Builtin(Base::Overlay)).unwrap();
        assert!(css.contains("[data-theme=\"overlay\"] {"));
        let tokens = declarations(&css);
        assert_eq!(tokens["--accent"], "#ede6d8");
        assert_eq!(tokens["--text-body"], "15px");
        assert_eq!(tokens["--ink-max"], "#f6f6f4");
        assert_eq!(
            tokens["--kbd-face"],
            "linear-gradient(180deg, #f3f3f0, #c6c6c2)"
        );
        assert_eq!(tokens["--kbd-ink"], "#1a1a18");
        for derived in [
            "--accent-tick",
            "--surface-menubar",
            "--focus-ring",
            "--surface-glass",
        ] {
            assert!(!tokens.contains_key(derived), "{derived} stays live CSS");
        }
    }

    #[test]
    fn a_preset_moves_rust_family_hue_and_length_tokens() {
        let (map, upstream) = repository();
        let mut preset = ThemePreset::new("Ember");
        preset.seeds.accent.hue = 30.0;
        preset.seeds.density = 1.5;
        preset.seeds.text_scale = 1.25;
        preset.seeds.sans_font = Some("Inter".into());
        preset.set_override(StyleKey::RowHover, StyleValue::Color([1.0, 0.0, 0.0, 0.5]));
        let css = generate(
            &map,
            &upstream,
            &ThemeInput::Preset {
                slug: "ember".into(),
                preset: Box::new(preset),
            },
        )
        .unwrap();
        assert!(css.contains("[data-theme=\"ember\"] {"));
        let tokens = declarations(&css);
        let forge =
            declarations(&generate(&map, &upstream, &ThemeInput::Builtin(Base::Forge)).unwrap());
        assert_ne!(
            tokens["--accent"], forge["--accent"],
            "rust: seeded by Rust"
        );
        assert_ne!(
            tokens["--accent-wash"], forge["--accent-wash"],
            "family: seeded here"
        );
        assert_eq!(
            tokens["--danger-rule"], forge["--danger-rule"],
            "other families stay"
        );
        assert_eq!(tokens["--hue-accent"], "30");
        assert_eq!(tokens["--hue-danger"], "25");
        assert_eq!(tokens["--h-panel-row"], "32px", "21px × 1.5, to whole px");
        assert_eq!(tokens["--h-list-row"], "33px", "Rust's list_row_height");
        assert_eq!(tokens["--text-key-glyph"], "15px", "12px × 1.25");
        // Overrides are kept at 8 bits per channel, as a preset file stores them.
        assert_eq!(tokens["--row-hover"], "rgb(255 0 0 / 0.502)", "an override");
        assert_eq!(
            tokens["--font-sans"],
            "'Inter', 'IBM Plex Sans', Helvetica, sans-serif"
        );
        assert_eq!(tokens["--port-float"], forge["--port-float"], "preserve");
    }

    #[test]
    fn preset_slugs_are_checked() {
        assert!(valid_slug("aldermoor-hearth2"));
        for bad in ["", "Forge", "forge", "overlay", "2x", "a b", "a_b"] {
            assert!(!valid_slug(bad), "{bad:?}");
        }
        assert_eq!(css_string("O'Neil \\ Sans"), "'O\\'Neil \\\\ Sans'");
    }
}
