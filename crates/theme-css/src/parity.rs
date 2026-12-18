//! Rust theme vs Forge DS: every `rust` token's DS value against the value
//! the resolved Rust theme gives it. See `docs/design/forge-web.md`, "Parity
//! test".
//!
//! Colours compare in sRGB, as both store them: within 2/255 per channel and
//! 0.01 alpha, slot by slot (gradient stops, shadow layers). Lengths compare
//! exactly. Known mismatches live in `forge/parity-allowlist.toml` with their
//! measured deltas; the test fails on a new mismatch, on a delta that grew, and
//! on an entry that now matches, so the list only shrinks.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use wgpu_gameui::{StyleValue, Theme, ThemeSeeds};

use crate::map::{Disposition, Source, TokenMap};
use crate::upstream::{Base, Upstream};
use crate::value::Value;

/// Colour channels may differ by this much, in 1/255 steps.
pub const CHANNEL_TOLERANCE: f32 = 2.0;
/// Alpha may differ by this much.
pub const ALPHA_TOLERANCE: f32 = 0.01;

/// How far one token's Rust value is from the DS value: the largest
/// difference over its slots.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delta {
    /// Largest colour channel difference, in 1/255 steps.
    pub channel: f32,
    /// Largest alpha difference.
    pub alpha: f32,
    /// Largest length difference, in the value's unit.
    pub length: f32,
}

impl Delta {
    /// Whether the difference is within the tolerances.
    pub fn matches(&self) -> bool {
        self.channel <= CHANNEL_TOLERANCE + 1e-3
            && self.alpha <= ALPHA_TOLERANCE + 1e-4
            && self.length <= 1e-4
    }

    /// Whether every part is at most `other`'s (allowing for rounding in
    /// the recorded figure).
    pub fn within(&self, other: &Delta) -> bool {
        self.channel <= other.channel + 1e-3
            && self.alpha <= other.alpha + 1e-3
            && self.length <= other.length + 1e-3
    }

    fn widen(&mut self, other: Delta) {
        self.channel = self.channel.max(other.channel);
        self.alpha = self.alpha.max(other.alpha);
        self.length = self.length.max(other.length);
    }
}

impl fmt::Display for Delta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "channel = {}, alpha = {}, length = {}",
            round3(self.channel),
            round3(self.alpha),
            round3(self.length)
        )
    }
}

fn round3(x: f32) -> f32 {
    (x * 1000.0).ceil() / 1000.0
}

/// The resolved theme a base is compared against, with the seeds that made it.
pub fn rust_theme(base: Base) -> (Theme, ThemeSeeds) {
    match base {
        Base::Forge => (Theme::forge(), ThemeSeeds::default()),
        Base::Overlay => (Theme::overlay(), ThemeSeeds::default()),
    }
}

/// One `rust` token's difference under `base`, or `None` for a token that
/// isn't `rust` there (or names only a font, which the DS and Rust spell
/// differently by design).
pub fn delta(
    map: &TokenMap,
    upstream: &Upstream,
    base: Base,
    theme: &Theme,
    seeds: &ThemeSeeds,
    token: &str,
) -> Option<Result<Delta, String>> {
    let entry = map.tokens.get(token)?;
    let Disposition::Rust(sources) = entry.disposition(base) else {
        return None;
    };
    let declared = upstream.tokens.get(token)?.effective(base)?;
    if let [Source::Font(_)] = sources[..] {
        return None;
    }
    if let [Source::Hue(family)] = sources[..] {
        let ds: f32 = declared.value.parse().ok()?;
        let rust = ds + seeds.color(family).hue - family.forge_hue();
        return Some(Ok(Delta {
            length: (rust - ds).abs(),
            ..Delta::default()
        }));
    }
    let value = match Value::parse(&declared.value, &|name| upstream.hue(name)) {
        Ok(value) => value,
        Err(e) => return Some(Err(e.to_string())),
    };
    let mut delta = Delta::default();
    let mut colors = value.colors();
    let mut lengths = value.lengths();
    for source in sources {
        match *source {
            Source::Keep => {
                colors.next();
            }
            Source::Key(key) => match theme.get(key) {
                Some(StyleValue::Color(rust)) => {
                    let Some(ds) = colors.next() else {
                        return Some(Err(format!("no colour for {}", key.name())));
                    };
                    let channel = (0..3)
                        .map(|i| (rust[i] - ds[i]).abs() * 255.0)
                        .fold(0.0, f32::max);
                    delta.widen(Delta {
                        channel,
                        alpha: (rust[3] - ds[3]).abs(),
                        length: 0.0,
                    });
                }
                Some(StyleValue::Scalar(rust)) => {
                    let Some((ds, _)) = lengths.next() else {
                        return Some(Err(format!("no length for {}", key.name())));
                    };
                    delta.widen(Delta {
                        length: (rust - ds).abs(),
                        ..Delta::default()
                    });
                }
                None => return Some(Err(format!("{} has no value", key.name()))),
            },
            Source::Hue(_) | Source::Font(_) => {
                return Some(Err("a hue or font source must be the only one".into()));
            }
        }
    }
    Some(Ok(delta))
}

/// A known mismatch.
#[derive(Clone, Debug, PartialEq)]
pub struct Allowed {
    pub delta: Delta,
    /// Where it was found: an area of `docs/design/forge-token-audit.md`, or
    /// the parity test itself.
    pub source: String,
    pub note: Option<String>,
}

/// `forge/parity-allowlist.toml`: `[forge]` and `[overlay]` tables of token
/// to [`Allowed`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Allowlist {
    pub entries: BTreeMap<(Base, String), Allowed>,
}

impl Allowlist {
    pub fn repository_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forge/parity-allowlist.toml")
    }

    pub fn parse(text: &str) -> Result<Allowlist, String> {
        let document: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut list = Allowlist::default();
        for (key, value) in &document {
            let base = Base::ALL
                .into_iter()
                .find(|b| b.slug() == key)
                .ok_or_else(|| format!("unknown table `{key}` (forge, overlay)"))?;
            let table = value
                .as_table()
                .ok_or_else(|| format!("`{key}` should be a table"))?;
            for (token, value) in table {
                let path = format!("{key}.{token}");
                let fields = value
                    .as_table()
                    .ok_or_else(|| format!("`{path}` should be a table"))?;
                let mut delta = Delta::default();
                let mut source = None;
                let mut note = None;
                for (field, value) in fields {
                    let number = || match value {
                        toml::Value::Float(f) => Ok(*f as f32),
                        toml::Value::Integer(i) => Ok(*i as f32),
                        _ => Err(format!("`{path}.{field}` should be a number")),
                    };
                    let string = || {
                        value
                            .as_str()
                            .map(str::to_owned)
                            .ok_or_else(|| format!("`{path}.{field}` should be a string"))
                    };
                    match field.as_str() {
                        "channel" => delta.channel = number()?,
                        "alpha" => delta.alpha = number()?,
                        "length" => delta.length = number()?,
                        "source" => source = Some(string()?),
                        "note" => note = Some(string()?),
                        other => return Err(format!("unknown key `{path}.{other}`")),
                    }
                }
                let source = source.ok_or_else(|| format!("`{path}` needs a `source`"))?;
                list.entries.insert(
                    (base, token.clone()),
                    Allowed {
                        delta,
                        source,
                        note,
                    },
                );
            }
        }
        Ok(list)
    }

    /// Everything the parity test reports: new mismatches (with the TOML line
    /// to allow them), grown deltas, and entries that now match.
    pub fn check(&self, map: &TokenMap, upstream: &Upstream) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen = Vec::new();
        for base in Base::ALL {
            let (theme, seeds) = rust_theme(base);
            for token in map.tokens.keys() {
                let Some(result) = delta(map, upstream, base, &theme, &seeds, token) else {
                    continue;
                };
                let delta = match result {
                    Ok(delta) => delta,
                    Err(e) => {
                        problems.push(format!("{token} ({}): {e}", base.slug()));
                        continue;
                    }
                };
                let key = (base, token.clone());
                match self.entries.get(&key) {
                    _ if delta.matches() => {}
                    None => problems.push(format!(
                        "new mismatch: [{}] \"{token}\" = {{ {delta}, source = \"\" }}",
                        base.slug()
                    )),
                    Some(allowed) => {
                        if !delta.within(&allowed.delta) {
                            problems.push(format!(
                                "{token} ({}) grew: now {delta}, allowed {}",
                                base.slug(),
                                allowed.delta
                            ));
                        }
                        seen.push(key);
                    }
                }
            }
        }
        for key in self.entries.keys() {
            if !seen.contains(key) {
                problems.push(format!(
                    "{} ({}) is allowlisted but now matches (or is no longer `rust`): remove it",
                    key.1,
                    key.0.slug()
                ));
            }
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upstream::{Declared, Token};

    fn upstream(tokens: &[(&str, &str)]) -> Upstream {
        let mut upstream = Upstream::default();
        for (name, value) in tokens {
            upstream.tokens.insert(
                (*name).into(),
                Token {
                    root: Some(Declared {
                        value: (*value).into(),
                        sheet: "tokens.css".into(),
                    }),
                    ..Token::default()
                },
            );
        }
        upstream
    }

    #[test]
    fn new_grown_and_healed_mismatches_are_reported() {
        // Forge's accent is oklch(0.74 0.11 200) = #3ebfc6, its travel 2px.
        let upstream = upstream(&[
            ("--same", "oklch(0.74 0.11 200)"),
            ("--close", "#3ec0c7"),
            ("--new", "#ff0000"),
            ("--grew", "rgb(62 191 198 / 0.5)"),
            ("--healed", "2px"),
            ("--keep", "inset 0 1px 0 #3ebfc6, 0 0 0 1px #000"),
        ]);
        let map = TokenMap::parse(
            r#"[tokens]
            "--same" = { rust = "accent" }
            "--close" = { rust = "accent" }
            "--new" = { rust = "accent" }
            "--grew" = { rust = "accent" }
            "--healed" = { rust = "travel" }
            "--keep" = { rust = ["accent", "-"] }
            "#,
        )
        .unwrap();
        let list = Allowlist::parse(
            r#"[forge]
            "--grew" = { alpha = 0.25, source = "test" }
            "--healed" = { length = 1, source = "test" }
            "#,
        )
        .unwrap();
        let mut problems = list.check(&map, &upstream);
        problems.retain(|p| !p.contains("(overlay)") && !p.contains("[overlay]"));
        let has = |prefix: &str| problems.iter().any(|p| p.starts_with(prefix));
        assert_eq!(problems.len(), 3, "{problems:#?}");
        assert!(has("new mismatch: [forge] \"--new\""), "{problems:#?}");
        assert!(has("--grew (forge) grew: now"), "{problems:#?}");
        assert!(
            has("--healed (forge) is allowlisted but now matches"),
            "{problems:#?}"
        );
    }

    #[test]
    fn allowlist_mistakes_are_errors() {
        assert!(Allowlist::parse("[other]").is_err());
        assert!(Allowlist::parse("[forge]\n\"--a\" = { alpha = 0.1 }").is_err());
        assert!(Allowlist::parse("[forge]\n\"--a\" = { alfa = 0.1, source = \"x\" }").is_err());
    }

    #[test]
    fn the_rust_themes_match_the_ds_or_are_allowlisted() {
        let upstream = Upstream::load(&Upstream::snapshot_dir()).unwrap();
        let map = TokenMap::parse(&std::fs::read_to_string(TokenMap::repository_path()).unwrap())
            .unwrap();
        let list =
            Allowlist::parse(&std::fs::read_to_string(Allowlist::repository_path()).unwrap())
                .unwrap();
        let problems = list.check(&map, &upstream);
        assert!(
            problems.is_empty(),
            "{} parity problems:\n{}",
            problems.len(),
            problems.join("\n")
        );
    }
}
