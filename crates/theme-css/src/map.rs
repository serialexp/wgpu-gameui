//! The token map (`forge/token-map.toml`): what every Forge DS custom
//! property becomes in a generated theme. See `docs/design/forge-web.md`,
//! "Token map".
//!
//! The file is one table, `[tokens]`, keyed by property name. A value is a
//! disposition, either a word or an inline table:
//!
//! ```toml
//! [tokens]
//! "--accent" = { rust = "accent", overlay = { rust = "accent" } }
//! "--key-face" = { rust = ["face_top", "face_bottom"] }
//! "--surface-menubar" = { family = "surface", overlay = "derived" }
//! "--gap-bar" = { length = "none" }
//! "--port-float" = "preserve"
//! "--cursor-default" = "static"
//! "--focus-ring" = { kind = "derived", note = "an outline in the accent" }
//! ```
//!
//! `overlay` gives the disposition under the Overlay theme when it differs;
//! `note` says why, where the disposition alone doesn't.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use wgpu_gameui::{ColorFamily, StyleKey, StyleShape};

use crate::upstream::{Base, Declared, Upstream};
use crate::value::{Unit, Value};

/// Where a `rust` token's value comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// A theme key: a colour, or a length in px (em for tracking).
    Key(StyleKey),
    /// A family's seed hue: the DS hue rotated as the seed rotates the family.
    /// The value must be a bare number.
    Hue(ColorFamily),
    /// A font family the preset may name; the value is a font stack.
    Font(FontRole),
    /// `-`: this colour slot keeps the DS value. Only for an achromatic
    /// colour (a black shade or white sheen beside a mapped one), which no
    /// seed would move anyway.
    Keep,
}

/// Which of the preset's fonts a [`Source::Font`] follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Sans,
    Mono,
}

impl Source {
    /// Parse a source name: a [`StyleKey`] name (`accent`, `ink.max`,
    /// `text_size.caption`), `hue.<family>`, `font.sans` / `font.mono`, or
    /// `-`.
    pub fn parse(name: &str) -> Option<Source> {
        if name == "-" {
            return Some(Source::Keep);
        }
        if let Some(family) = name.strip_prefix("hue.") {
            return ColorFamily::ALL
                .into_iter()
                .find(|f| f.name() == family)
                .map(Source::Hue);
        }
        match name {
            "font.sans" => return Some(Source::Font(FontRole::Sans)),
            "font.mono" => return Some(Source::Font(FontRole::Mono)),
            _ => {}
        }
        StyleKey::from_name(name).map(Source::Key)
    }

    /// The unit of a scalar key's length, or `None` for a key that is not a
    /// length (a colour, a duration).
    pub fn length_unit(key: StyleKey) -> Option<Unit> {
        match key {
            StyleKey::Tracking(_) => Some(Unit::Em),
            StyleKey::AnimationDuration | StyleKey::MenuHoverDelay => None,
            _ if key.shape() == Some(StyleShape::Scalar) => Some(Unit::Px),
            _ => None,
        }
    }
}

/// How a [`Disposition::Length`] token scales with a preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthScale {
    Density,
    Text,
    Radius,
    None,
}

/// What one token becomes in a generated theme.
#[derive(Clone, Debug, PartialEq)]
pub enum Disposition {
    /// From the resolved Rust theme: the value's colours, in order, are the
    /// colour sources and its lengths the length sources (lengths with no
    /// source keep the DS value).
    Rust(Vec<Source>),
    /// The DS value with every chromatic colour moved by this family's seed.
    Family(ColorFamily),
    /// A length, or a shorthand of lengths, scaled like this.
    Length(LengthScale),
    /// The DS value as written, in every theme.
    Preserve,
    /// Live CSS over other tokens, kept in the hand-written sheet; not
    /// generated.
    Derived,
    /// A theme-independent value kept in the hand-written sheet (cursors,
    /// motion, stacking order); not generated.
    Static,
}

impl Disposition {
    /// Whether the generator writes the token.
    pub fn is_generated(&self) -> bool {
        !matches!(self, Disposition::Derived | Disposition::Static)
    }
}

/// One token's dispositions.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub base: Disposition,
    /// Overlay's, when it differs from `base`.
    pub overlay: Option<Disposition>,
    pub note: Option<String>,
}

impl Entry {
    /// The disposition under `base`.
    pub fn disposition(&self, base: Base) -> &Disposition {
        match base {
            Base::Overlay => self.overlay.as_ref().unwrap_or(&self.base),
            Base::Forge => &self.base,
        }
    }
}

/// Why the map could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct MapError(pub String);

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MapError {}

fn error(message: impl Into<String>) -> MapError {
    MapError(message.into())
}

/// The whole map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenMap {
    pub tokens: BTreeMap<String, Entry>,
}

impl TokenMap {
    /// The map in this repository (`forge/token-map.toml`).
    pub fn repository_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forge/token-map.toml")
    }

    /// Read a map. Unknown keys, unknown sources and malformed dispositions
    /// are errors naming the token.
    pub fn parse(text: &str) -> Result<TokenMap, MapError> {
        let document: toml::Table = toml::from_str(text).map_err(|e| error(e.to_string()))?;
        let mut map = TokenMap::default();
        for (key, value) in &document {
            if key != "tokens" {
                return Err(error(format!("unknown key `{key}`")));
            }
            let table = value
                .as_table()
                .ok_or_else(|| error("`tokens` should be a table"))?;
            for (name, value) in table {
                let entry = parse_entry(value).map_err(|e| error(format!("{name}: {}", e.0)))?;
                map.tokens.insert(name.clone(), entry);
            }
        }
        Ok(map)
    }

    /// Everything wrong with the map against `upstream`: a token with no
    /// entry, an entry for no token, and a disposition that does not fit the
    /// value it would apply to. Empty when the map is complete and sound.
    pub fn check(&self, upstream: &Upstream) -> Vec<String> {
        let mut problems = Vec::new();
        for name in upstream.tokens.keys() {
            if !self.tokens.contains_key(name) {
                problems.push(format!("{name} has no disposition"));
            }
        }
        let hue = |name: &str| upstream.hue(name);
        for (name, entry) in &self.tokens {
            let Some(token) = upstream.tokens.get(name) else {
                problems.push(format!("{name} is mapped but is not a DS token"));
                continue;
            };
            if token.root.is_none() && token.overlay.is_none() {
                problems.push(format!("{name} is only declared for touch density"));
                continue;
            }
            for base in Base::ALL {
                let Some(declared) = token.effective(base) else {
                    continue;
                };
                // Overlay seeing the root's declaration under the same
                // disposition is the Forge check again.
                let same_as_forge = base == Base::Overlay
                    && token.overlay.is_none()
                    && token.root.is_some()
                    && entry.overlay.is_none();
                if same_as_forge {
                    continue;
                }
                if let Err(problem) = check_disposition(entry.disposition(base), declared, &hue) {
                    problems.push(format!("{name} ({}): {problem}", base.slug()));
                }
            }
        }
        problems
    }
}

fn check_disposition(
    disposition: &Disposition,
    declared: &Declared,
    hue: &dyn Fn(&str) -> Option<f32>,
) -> Result<(), String> {
    let parsed = || Value::parse(&declared.value, hue).map_err(|e| e.to_string());
    let chromatic = |value: &Value| {
        value
            .colors()
            .filter(|c| ColorFamily::classify(*c, false).is_some())
            .count()
    };
    match disposition {
        Disposition::Rust(sources) => {
            if let [Source::Hue(_)] = sources[..] {
                return declared.value.parse::<f32>().map(|_| ()).map_err(|_| {
                    format!("a hue source needs a bare number, not {:?}", declared.value)
                });
            }
            if let [Source::Font(_)] = sources[..] {
                return Ok(());
            }
            let value = parsed()?;
            let mut colors = Vec::new();
            let mut lengths = Vec::new();
            for source in sources {
                match *source {
                    Source::Keep => colors.push(None),
                    Source::Key(key) if key.is_color() => colors.push(Some(key)),
                    Source::Key(key) => match Source::length_unit(key) {
                        Some(unit) => lengths.push((key, unit)),
                        None => return Err(format!("{} is not a colour or a length", key.name())),
                    },
                    _ => return Err("a hue or font source must be the only one".into()),
                }
            }
            let value_colors = value.colors().count();
            if colors.is_empty() {
                if chromatic(&value) > 0 {
                    return Err("has chromatic colours but no colour source".into());
                }
            } else if colors.len() != value_colors {
                return Err(format!(
                    "{} colour sources for {value_colors} colours",
                    colors.len()
                ));
            }
            for (source, color) in colors.iter().zip(value.colors()) {
                if source.is_none() && ColorFamily::classify(color, false).is_some() {
                    return Err("`-` keeps a chromatic colour no seed would then move".into());
                }
            }
            if colors.iter().all(Option::is_none) && !colors.is_empty() && lengths.is_empty() {
                return Err("every source is `-`: that is `preserve`".into());
            }
            let value_lengths: Vec<Unit> = value.lengths().map(|(_, unit)| unit).collect();
            if !lengths.is_empty() {
                if lengths.len() != value_lengths.len() {
                    return Err(format!(
                        "{} length sources for {} lengths",
                        lengths.len(),
                        value_lengths.len()
                    ));
                }
                for ((key, unit), found) in lengths.iter().zip(&value_lengths) {
                    if unit != found {
                        return Err(format!(
                            "{} is in {} but the value is in {}",
                            key.name(),
                            unit.suffix(),
                            found.suffix()
                        ));
                    }
                }
            }
            Ok(())
        }
        Disposition::Family(family) => {
            let value = parsed()?;
            let text = *family == ColorFamily::Ink;
            let mut any = false;
            for color in value.colors() {
                let Some(found) = ColorFamily::classify(color, text) else {
                    continue;
                };
                any = true;
                if found != *family {
                    return Err(format!(
                        "has a colour in the {} family, not {}",
                        found.name(),
                        family.name()
                    ));
                }
            }
            if any {
                Ok(())
            } else {
                Err("has no chromatic colour for a seed to move".into())
            }
        }
        Disposition::Length(scale) => {
            let value = parsed()?;
            if value.colors().next().is_some() {
                return Err("a length must not hold a colour".into());
            }
            let units: Vec<Unit> = value.lengths().map(|(_, unit)| unit).collect();
            if units.is_empty() {
                return Err("has no px or em length".into());
            }
            if *scale != LengthScale::None && units.iter().any(|u| *u != Unit::Px) {
                return Err("only px lengths scale".into());
            }
            Ok(())
        }
        Disposition::Preserve => Ok(()),
        Disposition::Derived => {
            if !declared.is_hand_written() {
                return Err(format!("derived, but declared in {}", declared.sheet));
            }
            if !declared.value.contains("var(") {
                return Err(format!(
                    "derived, but {:?} uses no other token",
                    declared.value
                ));
            }
            Ok(())
        }
        Disposition::Static => {
            if declared.is_hand_written() {
                Ok(())
            } else {
                Err(format!("static, but declared in {}", declared.sheet))
            }
        }
    }
}

fn parse_entry(value: &toml::Value) -> Result<Entry, MapError> {
    if let Some(word) = value.as_str() {
        return Ok(Entry {
            base: parse_word(word)?,
            overlay: None,
            note: None,
        });
    }
    let table = value.as_table().ok_or_else(|| {
        error(format!(
            "should be a word or a table, not {}",
            value.type_str()
        ))
    })?;
    let mut note = None;
    let mut overlay = None;
    let mut rest = toml::Table::new();
    for (key, value) in table {
        match key.as_str() {
            "note" => {
                note = Some(
                    value
                        .as_str()
                        .ok_or_else(|| error("`note` should be a string"))?
                        .to_owned(),
                )
            }
            "overlay" => {
                overlay = Some(match value.as_str() {
                    Some(word) => parse_word(word)?,
                    None => parse_kind(
                        value
                            .as_table()
                            .ok_or_else(|| error("`overlay` should be a word or a table"))?,
                    )?,
                })
            }
            _ => {
                rest.insert(key.clone(), value.clone());
            }
        }
    }
    Ok(Entry {
        base: parse_kind(&rest)?,
        overlay,
        note,
    })
}

fn parse_word(word: &str) -> Result<Disposition, MapError> {
    match word {
        "preserve" => Ok(Disposition::Preserve),
        "derived" => Ok(Disposition::Derived),
        "static" => Ok(Disposition::Static),
        other => Err(error(format!(
            "unknown disposition `{other}` (preserve, derived, static, or a table)"
        ))),
    }
}

fn parse_kind(table: &toml::Table) -> Result<Disposition, MapError> {
    let mut found = None;
    for (key, value) in table {
        if found.is_some() {
            return Err(error(format!("`{key}`: one disposition per token")));
        }
        let string = || {
            value
                .as_str()
                .ok_or_else(|| error(format!("`{key}` should be a string")))
        };
        found = Some(match key.as_str() {
            "kind" => parse_word(string()?)?,
            "rust" => {
                let names: Vec<&str> = match value {
                    toml::Value::String(name) => vec![name.as_str()],
                    toml::Value::Array(items) => items
                        .iter()
                        .map(|item| {
                            item.as_str()
                                .ok_or_else(|| error("`rust` entries should be strings"))
                        })
                        .collect::<Result<_, _>>()?,
                    _ => return Err(error("`rust` should be a name or a list of names")),
                };
                if names.is_empty() {
                    return Err(error("`rust` names no source"));
                }
                let sources = names
                    .iter()
                    .map(|name| {
                        Source::parse(name).ok_or_else(|| error(format!("unknown source `{name}`")))
                    })
                    .collect::<Result<_, _>>()?;
                Disposition::Rust(sources)
            }
            "family" => {
                let name = string()?;
                Disposition::Family(
                    ColorFamily::ALL
                        .into_iter()
                        .find(|f| f.name() == name)
                        .ok_or_else(|| error(format!("unknown family `{name}`")))?,
                )
            }
            "length" => Disposition::Length(match string()? {
                "density" => LengthScale::Density,
                "text" => LengthScale::Text,
                "radius" => LengthScale::Radius,
                "none" => LengthScale::None,
                other => {
                    return Err(error(format!(
                        "unknown length scale `{other}` (density, text, radius, none)"
                    )));
                }
            }),
            other => return Err(error(format!("unknown key `{other}`"))),
        });
    }
    found.ok_or_else(|| error("no disposition"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upstream::Token;

    fn declared(value: &str, sheet: &str) -> Declared {
        Declared {
            value: value.into(),
            sheet: sheet.into(),
        }
    }

    fn upstream(tokens: &[(&str, &str, &str)]) -> Upstream {
        let mut upstream = Upstream::default();
        for (name, value, sheet) in tokens {
            upstream.tokens.insert(
                (*name).into(),
                Token {
                    root: Some(declared(value, sheet)),
                    ..Token::default()
                },
            );
        }
        upstream
    }

    #[test]
    fn every_form_parses() {
        let map = TokenMap::parse(
            r#"
            [tokens]
            "--a" = "preserve"
            "--b" = { rust = ["face_top", "face_bottom"], overlay = "derived" }
            "--c" = { family = "surface", note = "why" }
            "--d" = { length = "density" }
            "--e" = { kind = "static" }
            "--f" = { rust = "hue.accent" }
            "--g" = { rust = "ink.max", overlay = { family = "ink" } }
            "--h" = { rust = ["edge_highlight_pressed", "-"] }
            "#,
        )
        .unwrap();
        let b = &map.tokens["--b"];
        assert_eq!(
            b.base,
            Disposition::Rust(vec![
                Source::Key(StyleKey::FaceTop),
                Source::Key(StyleKey::FaceBottom)
            ])
        );
        assert_eq!(b.disposition(Base::Overlay), &Disposition::Derived);
        assert_eq!(map.tokens["--c"].note.as_deref(), Some("why"));
        assert_eq!(
            map.tokens["--h"].base,
            Disposition::Rust(vec![
                Source::Key(StyleKey::EdgeHighlightPressed),
                Source::Keep
            ])
        );
        assert_eq!(
            map.tokens["--f"].base,
            Disposition::Rust(vec![Source::Hue(ColorFamily::Accent)])
        );
        assert_eq!(
            map.tokens["--g"].disposition(Base::Overlay),
            &Disposition::Family(ColorFamily::Ink)
        );
    }

    #[test]
    fn mistakes_are_errors_that_name_the_token() {
        for (text, needle) in [
            (
                r#"[tokens]
"--a" = "keep""#,
                "--a",
            ),
            (
                r#"[tokens]
"--a" = { rust = "no_such_key" }"#,
                "no_such_key",
            ),
            (
                r#"[tokens]
"--a" = { family = "surface", length = "none" }"#,
                "one disposition",
            ),
            (
                r#"[tokens]
"--a" = { note = "x" }"#,
                "no disposition",
            ),
            (r#"[other]"#, "unknown key"),
        ] {
            let message = TokenMap::parse(text).unwrap_err().0;
            assert!(message.contains(needle), "{message:?} lacks {needle:?}");
        }
    }

    #[test]
    fn check_finds_missing_extra_and_ill_fitting_entries() {
        let upstream = upstream(&[
            ("--accent", "oklch(0.74 0.11 200)", "tokens.css"),
            (
                "--key-face",
                "linear-gradient(180deg, rgba(255,255,255,0.16), rgba(255,255,255,0.06))",
                "tokens/colors.css",
            ),
            ("--pad-well", "5px 7px", "tokens/geometry.css"),
            ("--ring", "1px solid var(--accent)", "tokens/depth.css"),
            ("--z", "3", "tokens.css"),
            ("--unmapped", "1px", "tokens.css"),
        ]);
        let map = TokenMap::parse(
            r#"
            [tokens]
            "--accent" = { family = "danger" }
            "--key-face" = { rust = ["face_top"] }
            "--pad-well" = { rust = ["well_pad_y", "well_pad_x"] }
            "--ring" = "derived"
            "--z" = "static"
            "--gone" = "preserve"
            "#,
        )
        .unwrap();
        let problems = map.check(&upstream);
        let has = |needle: &str| problems.iter().any(|p| p.contains(needle));
        assert!(has("--unmapped has no disposition"), "{problems:#?}");
        assert!(
            has("--gone is mapped but is not a DS token"),
            "{problems:#?}"
        );
        assert!(
            has("--accent (forge): has a colour in the accent family, not danger"),
            "{problems:#?}"
        );
        assert!(
            has("--key-face (forge): 1 colour sources for 2 colours"),
            "{problems:#?}"
        );
        assert!(
            has("--z (forge): static, but declared in tokens.css"),
            "{problems:#?}"
        );
        assert!(!has("--pad-well"), "{problems:#?}");
        assert!(!has("--ring"), "{problems:#?}");
        assert_eq!(problems.len(), 5, "{problems:#?}");
    }

    #[test]
    fn length_and_rust_units_must_fit() {
        let upstream = upstream(&[
            ("--track", "0.14em", "tokens.css"),
            ("--pad", "0.5em", "tokens.css"),
            ("--hue", "200", "tokens.css"),
            ("--glow", "0 0 6px oklch(0.78 0.14 75 / 0.2)", "tokens.css"),
            (
                "--pressed",
                "inset 0 1px 0 rgba(255,255,255,0.07), inset 0 2px 3px rgba(0,0,0,0.4)",
                "tokens.css",
            ),
            (
                "--mixed",
                "0 0 0 1px #000, 0 0 0 2px oklch(0.74 0.11 200)",
                "tokens.css",
            ),
        ]);
        let map = TokenMap::parse(
            r#"
            [tokens]
            "--track" = { rust = "tracking.caption" }
            "--pad" = { length = "density" }
            "--hue" = { rust = "hue.accent" }
            "--glow" = { length = "none" }
            "--pressed" = { rust = ["edge_highlight_pressed", "-"] }
            "--mixed" = { rust = ["inner_shadow", "-"] }
            "#,
        )
        .unwrap();
        let problems = map.check(&upstream);
        assert_eq!(
            problems,
            [
                "--glow (forge): a length must not hold a colour",
                "--mixed (forge): `-` keeps a chromatic colour no seed would then move",
                "--pad (forge): only px lengths scale",
            ]
        );
    }

    #[test]
    fn the_repository_map_covers_every_token_soundly() {
        let upstream = Upstream::load(&Upstream::snapshot_dir()).unwrap();
        let text = std::fs::read_to_string(TokenMap::repository_path()).unwrap();
        let map = TokenMap::parse(&text).unwrap();
        assert_eq!(map.tokens.len(), upstream.tokens.len());
        let problems = map.check(&upstream);
        assert!(
            problems.is_empty(),
            "{} problems in forge/token-map.toml:\n{}",
            problems.len(),
            problems.join("\n")
        );
    }
}
