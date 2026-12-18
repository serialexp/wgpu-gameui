//! The custom-property declarations in a CSS sheet, by the scope that sets
//! them.
//!
//! This reads the Forge DS token sheets, which keep every token in a handful
//! of flat rules. A custom property anywhere else (an unknown selector, an
//! `@media` block) is an error rather than something skipped, so an upstream
//! change that puts tokens somewhere new forces a decision instead of being
//! lost.

use std::fmt;

/// Where a declaration applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    /// `:root` or `:root, [data-theme="forge"]`: Forge, and the base every
    /// other theme starts from.
    Root,
    /// `[data-theme="overlay"]`.
    Overlay,
    /// `[data-density="touch"]`: the touch density, whatever the theme.
    Touch,
}

impl Scope {
    /// The scope a rule's selector names, if it is one of the token scopes.
    pub fn of_selector(selector: &str) -> Option<Scope> {
        let compact: String = selector.chars().filter(|c| !c.is_whitespace()).collect();
        match compact.replace('\'', "\"").as_str() {
            ":root" | ":root,[data-theme=\"forge\"]" => Some(Scope::Root),
            "[data-theme=\"overlay\"]" => Some(Scope::Overlay),
            "[data-density=\"touch\"]" => Some(Scope::Touch),
            _ => None,
        }
    }
}

/// One `--name: value` declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub scope: Scope,
    /// The property name, with its leading `--`.
    pub name: String,
    /// The value, trimmed, with each run of whitespace made one space.
    pub value: String,
}

/// Why a sheet could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetError(pub String);

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SheetError {}

/// Every custom-property declaration in `css`, in source order.
pub fn declarations(css: &str) -> Result<Vec<Declaration>, SheetError> {
    let css = strip_comments(css);
    let mut out = Vec::new();
    let mut rest = css.as_str();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok(out);
        }
        let end = find_top_level(rest, &['{', ';'])
            .ok_or_else(|| SheetError(format!("unterminated rule at {:?}", snippet(rest))))?;
        let prelude = rest[..end].trim();
        if rest.as_bytes()[end] == b';' {
            // A statement: `@import`, `@charset`.
            if !prelude.starts_with('@') {
                return Err(SheetError(format!("stray declaration {prelude:?}")));
            }
            rest = &rest[end + 1..];
            continue;
        }
        let close = block_end(rest, end)
            .ok_or_else(|| SheetError(format!("unclosed block after {prelude:?}")))?;
        let body = &rest[end + 1..close];
        rest = &rest[close + 1..];
        if prelude.starts_with('@') {
            // `@keyframes`, `@font-face`, `@media`: no tokens may hide here.
            if let Some(name) = first_custom_property(body) {
                return Err(SheetError(format!("{name} is declared inside {prelude:?}")));
            }
            continue;
        }
        let scope = Scope::of_selector(prelude);
        for item in split_top_level(body, ';') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let Some(colon) = item.find(':') else {
                return Err(SheetError(format!("{item:?} in {prelude:?} has no `:`")));
            };
            let name = item[..colon].trim();
            if !name.starts_with("--") {
                continue;
            }
            let Some(scope) = scope else {
                return Err(SheetError(format!(
                    "{name} is declared under {prelude:?}, which is not a token scope"
                )));
            };
            out.push(Declaration {
                scope,
                name: name.to_owned(),
                value: collapse_whitespace(&item[colon + 1..]),
            });
        }
    }
}

fn snippet(s: &str) -> &str {
    &s[..s.len().min(60)]
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => return out,
        }
        out.push(' ');
    }
    out.push_str(rest);
    out
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Walks `s` outside strings, calling `f` with each byte's index and the
/// bracket depth before it; stops when `f` returns `true`.
fn scan(s: &str, mut f: impl FnMut(usize, u8, usize) -> bool) -> Option<usize> {
    let mut depth = 0usize;
    let mut quote = None;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else {
            if f(i, b, depth) {
                return Some(i);
            }
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn find_top_level(s: &str, targets: &[char]) -> Option<usize> {
    scan(s, |_, b, depth| {
        depth == 0 && targets.contains(&(b as char))
    })
}

/// The index of the `}` closing the `{` at `open`.
fn block_end(s: &str, open: usize) -> Option<usize> {
    let mut seen_open = false;
    scan(s, |i, b, depth| {
        if i == open {
            seen_open = true;
            return false;
        }
        seen_open && b == b'}' && depth == 1
    })
}

fn split_top_level(s: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    scan(s, |i, b, depth| {
        if depth == 0 && b as char == separator {
            parts.push(&s[start..i]);
            start = i + 1;
        }
        false
    });
    parts.push(&s[start..]);
    parts
}

fn first_custom_property(body: &str) -> Option<String> {
    let mut found = None;
    scan(body, |i, b, _| {
        if b == b'-' && body[i..].starts_with("--") {
            let before = body[..i].trim_end();
            let starts_declaration = before.is_empty() || before.ends_with(['{', ';']);
            let name_len = body[i..]
                .bytes()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b'_')
                .count();
            if starts_declaration && body[i + name_len..].trim_start().starts_with(':') {
                found = Some(body[i..i + name_len].to_owned());
                return true;
            }
        }
        false
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(css: &str) -> Vec<(Scope, String, String)> {
        declarations(css)
            .unwrap()
            .into_iter()
            .map(|d| (d.scope, d.name, d.value))
            .collect()
    }

    #[test]
    fn reads_every_token_scope() {
        let css = r#"
            @import "./a.css"; /* a comment; with { braces } */
            :root, [data-theme="forge"] { --a: #fff; --b: 1px  solid
                var(--a); }
            :root { --c: 2px }
            [data-theme="overlay"] { --a: rgb(0 0 0 / 0.5); }
            [data-density="touch"] { --c: 44px; }
        "#;
        assert_eq!(
            names(css),
            [
                (Scope::Root, "--a".into(), "#fff".into()),
                (Scope::Root, "--b".into(), "1px solid var(--a)".into()),
                (Scope::Root, "--c".into(), "2px".into()),
                (Scope::Overlay, "--a".into(), "rgb(0 0 0 / 0.5)".into()),
                (Scope::Touch, "--c".into(), "44px".into()),
            ]
        );
    }

    #[test]
    fn strings_and_urls_keep_their_semicolons_and_braces() {
        let css = r#":root { --u: url("data:a;b{c}") 4 3, default; --f: 'A; B', serif; }"#;
        assert_eq!(
            names(css),
            [
                (
                    Scope::Root,
                    "--u".into(),
                    r#"url("data:a;b{c}") 4 3, default"#.into()
                ),
                (Scope::Root, "--f".into(), "'A; B', serif".into()),
            ]
        );
    }

    #[test]
    fn other_rules_are_skipped_when_they_hold_no_tokens() {
        let css = "@keyframes spin { to { transform: rotate(360deg); } }
                   .type-row { font-size: 11px; }
                   a:hover { color: var(--accent); }
                   :root { --x: 1; }";
        assert_eq!(names(css), [(Scope::Root, "--x".into(), "1".into())]);
    }

    #[test]
    fn tokens_outside_the_token_scopes_are_errors() {
        assert!(declarations(".card { --x: 1px; }").is_err());
        assert!(declarations("@media (pointer: coarse) { :root { --x: 1px; } }").is_err());
        assert!(declarations(":root { --x: 1px; ").is_err());
    }
}
