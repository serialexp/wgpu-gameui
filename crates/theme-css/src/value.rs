//! CSS custom-property values: find the colours and lengths in one, rewrite
//! them, and print the value back with everything else as it was.
//!
//! It covers the syntaxes the Forge DS uses: `#rgb[a]`, `#rrggbb[aa]`,
//! `rgb()`/`rgba()` in comma and space forms, `oklch()` with an optional
//! alpha and with `var(--hue-*)` for the hue, and all of these inside
//! gradients, shadow lists and other functions. Lengths are picked out when
//! they are in `px` or `em`; every other unit stays text.

use std::fmt;

/// An sRGB-encoded, straight-alpha colour in `[0, 1]`: the crate convention
/// of `wgpu_gameui::color`.
pub type Rgba = [f32; 4];

/// A parsed value: verbatim text, with the colours and lengths picked out.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq)]
enum Part {
    /// Printed as it is.
    Text(String),
    /// A colour literal. `text` is how the source wrote it, printed while the
    /// colour is unchanged.
    Color {
        text: String,
        color: Rgba,
        original: Rgba,
    },
    /// A length. `text` is how the source wrote it.
    Length {
        text: String,
        value: f32,
        original: f32,
        unit: Unit,
    },
}

/// The unit of a length in a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Px,
    Em,
}

impl Unit {
    /// The unit as CSS writes it.
    pub const fn suffix(self) -> &'static str {
        match self {
            Unit::Px => "px",
            Unit::Em => "em",
        }
    }
}

/// Why a value could not be parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub value: String,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.value, self.message)
    }
}

impl std::error::Error for ParseError {}

impl Value {
    /// Parse `text`. `hue` resolves a `var(--hue-*)` inside an `oklch()` to
    /// degrees (it gets the variable name, `--hue-accent`); a hue it does not
    /// know is an error.
    pub fn parse(text: &str, hue: &dyn Fn(&str) -> Option<f32>) -> Result<Self, ParseError> {
        let error = |message: String| ParseError {
            value: text.to_owned(),
            message,
        };
        let mut parts = Vec::new();
        let mut verbatim = String::new();
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let rest = &text[i..];
            if bytes[i] == b'#' {
                let len = rest[1..].bytes().take_while(u8::is_ascii_hexdigit).count();
                let literal = &rest[..1 + len];
                let color = parse_hex(&literal[1..])
                    .ok_or_else(|| error(format!("{literal:?} is not a hex colour")))?;
                flush(&mut verbatim, &mut parts);
                parts.push(Part::Color {
                    text: literal.to_owned(),
                    color,
                    original: color,
                });
                i += literal.len();
            } else if is_ident_start(rest) {
                let len = ident_len(rest);
                let name = &rest[..len];
                let call = rest[len..].starts_with('(');
                let lower = name.to_ascii_lowercase();
                if call && matches!(lower.as_str(), "rgb" | "rgba" | "oklch") {
                    let close = matching_paren(rest, len)
                        .ok_or_else(|| error(format!("{name}( is not closed")))?;
                    let literal = &rest[..=close];
                    let args = &rest[len + 1..close];
                    let color = if lower == "oklch" {
                        parse_oklch(args, hue)
                    } else {
                        parse_rgb(args)
                    }
                    .map_err(|m| error(format!("{literal}: {m}")))?;
                    flush(&mut verbatim, &mut parts);
                    parts.push(Part::Color {
                        text: literal.to_owned(),
                        color,
                        original: color,
                    });
                    i += literal.len();
                } else {
                    // Any other identifier or function name (`var`,
                    // `linear-gradient`, `blur`, `inset`…) is text; a
                    // function's arguments are scanned like the rest.
                    verbatim.push_str(name);
                    i += len;
                }
            } else if let Some(len) = number_len(rest) {
                let number = &rest[..len];
                let unit_len = rest[len..]
                    .bytes()
                    .take_while(|b| b.is_ascii_alphabetic() || *b == b'%')
                    .count();
                let unit = match rest[len..len + unit_len].to_ascii_lowercase().as_str() {
                    "px" => Some(Unit::Px),
                    "em" => Some(Unit::Em),
                    _ => None,
                };
                if let Some(unit) = unit {
                    let value: f32 = number
                        .parse()
                        .map_err(|_| error(format!("{number:?} is not a number")))?;
                    flush(&mut verbatim, &mut parts);
                    parts.push(Part::Length {
                        text: rest[..len + unit_len].to_owned(),
                        value,
                        original: value,
                        unit,
                    });
                } else {
                    verbatim.push_str(&rest[..len + unit_len]);
                }
                i += len + unit_len;
            } else {
                let ch = rest.chars().next().unwrap();
                verbatim.push(ch);
                i += ch.len_utf8();
            }
        }
        flush(&mut verbatim, &mut parts);
        Ok(Self { parts })
    }

    /// The colours in the value, in order.
    pub fn colors(&self) -> impl Iterator<Item = Rgba> + '_ {
        self.parts.iter().filter_map(|part| match part {
            Part::Color { color, .. } => Some(*color),
            _ => None,
        })
    }

    /// The lengths in the value, in order.
    pub fn lengths(&self) -> impl Iterator<Item = (f32, Unit)> + '_ {
        self.parts.iter().filter_map(|part| match part {
            Part::Length { value, unit, .. } => Some((*value, *unit)),
            _ => None,
        })
    }

    /// Whether the value is nothing but text: no colour and no length.
    pub fn is_text(&self) -> bool {
        self.parts.iter().all(|part| matches!(part, Part::Text(_)))
    }

    /// Replace every colour with `f` of it.
    pub fn map_colors(&mut self, mut f: impl FnMut(Rgba) -> Rgba) {
        for part in &mut self.parts {
            if let Part::Color { color, .. } = part {
                *color = f(*color);
            }
        }
    }

    /// Replace every length with `f` of it and its unit.
    pub fn map_lengths(&mut self, mut f: impl FnMut(f32, Unit) -> f32) {
        for part in &mut self.parts {
            if let Part::Length { value, unit, .. } = part {
                *value = f(*value, *unit);
            }
        }
    }
}

impl fmt::Display for Value {
    /// The value as CSS. Unchanged colours and lengths print as the source
    /// wrote them, except a colour with a `var(--hue-*)`, which prints as the
    /// colour it resolved to; changed colours as `#rrggbb` (opaque) or
    /// `rgb(r g b / a)`, changed lengths as `<n><unit>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in &self.parts {
            match part {
                Part::Text(text) => f.write_str(text)?,
                Part::Color {
                    text,
                    color,
                    original,
                } => {
                    // A hue variable is resolved when parsing; printing it back
                    // would let the runtime value of the variable move the
                    // colour a second time.
                    if color == original && !text.contains("var(") {
                        f.write_str(text)?;
                    } else {
                        write_color(f, *color)?;
                    }
                }
                Part::Length {
                    text,
                    value,
                    original,
                    unit,
                } => {
                    if value == original {
                        f.write_str(text)?;
                    } else {
                        write!(f, "{}{}", format_number(*value), unit.suffix())?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn flush(verbatim: &mut String, parts: &mut Vec<Part>) {
    if !verbatim.is_empty() {
        parts.push(Part::Text(std::mem::take(verbatim)));
    }
}

/// Print `color` as CSS: `#rrggbb` when opaque, else `rgb(r g b / a)`.
pub fn write_color(f: &mut impl fmt::Write, color: Rgba) -> fmt::Result {
    let [r, g, b, _] = wgpu_gameui::color::to_rgba8(color);
    let alpha = color[3].clamp(0.0, 1.0);
    if alpha >= 1.0 {
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    } else {
        write!(f, "rgb({r} {g} {b} / {})", format_number(alpha))
    }
}

/// `n` with at most three decimals and no trailing zeros.
pub fn format_number(n: f32) -> String {
    let text = format!("{n:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

fn is_ident_start(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => true,
        Some('-') => {
            matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '-' || c == '_')
        }
        _ => false,
    }
}

fn ident_len(s: &str) -> usize {
    s.bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
        .count()
}

/// The length of the number `s` starts with: `12`, `-3`, `.5`, `0.25`, `+1e3`.
fn number_len(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    if matches!(bytes.first(), Some(b'-' | b'+')) {
        i += 1;
    }
    let digits_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == digits_start {
        return None;
    }
    // An exponent, only when digits follow it (so `1em` stays a unit).
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        let mut j = i + 1;
        if matches!(bytes.get(j), Some(b'-' | b'+')) {
            j += 1;
        }
        if bytes.get(j).is_some_and(u8::is_ascii_digit) {
            i = j;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    Some(i)
}

/// The index of the `)` closing the `(` at `open`.
fn matching_paren(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, b) in s.bytes().enumerate().skip(open) {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_hex(digits: &str) -> Option<Rgba> {
    let nibble = |i: usize| u8::from_str_radix(&digits[i..=i], 16).ok().map(|v| v * 17);
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    let channels: [u8; 4] = match digits.len() {
        3 => [nibble(0)?, nibble(1)?, nibble(2)?, 255],
        4 => [nibble(0)?, nibble(1)?, nibble(2)?, nibble(3)?],
        6 => [byte(0)?, byte(2)?, byte(4)?, 255],
        8 => [byte(0)?, byte(2)?, byte(4)?, byte(6)?],
        _ => return None,
    };
    Some(channels.map(|c| c as f32 / 255.0))
}

/// Split function arguments into components and an optional alpha:
/// `1, 2, 3, 0.5` (legacy commas) or `1 2 3 / 0.5` (modern).
fn split_args(args: &str) -> Result<(Vec<&str>, Option<&str>), String> {
    let (main, alpha) = match args.split_once('/') {
        Some((main, alpha)) => (main, Some(alpha.trim())),
        None => (args, None),
    };
    if main.contains(',') {
        if alpha.is_some() {
            return Err("mixes commas with a / alpha".into());
        }
        let mut items: Vec<&str> = main.split(',').map(str::trim).collect();
        let alpha = if items.len() == 4 { items.pop() } else { None };
        Ok((items, alpha))
    } else {
        Ok((main.split_whitespace().collect(), alpha))
    }
}

/// A number, or a percentage of `percent_of`.
fn number(text: &str, percent_of: f32) -> Result<f32, String> {
    match text.strip_suffix('%') {
        Some(p) => p
            .trim()
            .parse::<f32>()
            .map(|v| v / 100.0 * percent_of)
            .map_err(|_| format!("{text:?} is not a percentage")),
        None => text
            .parse()
            .map_err(|_| format!("{text:?} is not a number")),
    }
}

fn parse_alpha(alpha: Option<&str>) -> Result<f32, String> {
    alpha.map_or(Ok(1.0), |a| number(a, 1.0))
}

fn parse_rgb(args: &str) -> Result<Rgba, String> {
    let (items, alpha) = split_args(args)?;
    let [r, g, b] = items[..] else {
        return Err(format!("needs three channels, has {}", items.len()));
    };
    let channel = |t: &str| number(t, 255.0).map(|v| v / 255.0);
    Ok([channel(r)?, channel(g)?, channel(b)?, parse_alpha(alpha)?])
}

fn parse_oklch(args: &str, hue: &dyn Fn(&str) -> Option<f32>) -> Result<Rgba, String> {
    let (items, alpha) = split_args(args)?;
    let [l, c, h] = items[..] else {
        return Err(format!("needs three components, has {}", items.len()));
    };
    let l = number(l, 1.0)?;
    let c = number(c, 0.4)?;
    let h = if let Some(var) = h.strip_prefix("var(").and_then(|v| v.strip_suffix(')')) {
        let name = var.trim();
        hue(name).ok_or_else(|| format!("unknown hue variable {name}"))?
    } else {
        number(h.trim_end_matches("deg"), 1.0)?
    };
    Ok(wgpu_gameui::color::oklch(l, c, h, parse_alpha(alpha)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_hues(_: &str) -> Option<f32> {
        None
    }

    fn parse(text: &str) -> Value {
        Value::parse(text, &no_hues).unwrap()
    }

    fn rgba8(value: &Value) -> Vec<[u8; 4]> {
        value.colors().map(wgpu_gameui::color::to_rgba8).collect()
    }

    #[test]
    fn hex_in_every_length() {
        let v = parse("#fff #ffff #3ebfc6 #3ebfc680");
        assert_eq!(
            rgba8(&v),
            [
                [255, 255, 255, 255],
                [255, 255, 255, 255],
                [62, 191, 198, 255],
                [62, 191, 198, 128]
            ]
        );
    }

    #[test]
    fn rgb_in_comma_and_space_forms() {
        let v = parse("rgba(255,255,255,0.06) rgb(0 0 0 / 50%) rgb(10, 20, 30) rgb(100% 0% 0%)");
        assert_eq!(
            rgba8(&v),
            [
                [255, 255, 255, 15],
                [0, 0, 0, 128],
                [10, 20, 30, 255],
                [255, 0, 0, 255]
            ]
        );
    }

    #[test]
    fn oklch_with_alpha_and_hue_variables() {
        let hues = |name: &str| (name == "--hue-accent").then_some(200.0);
        let v = Value::parse(
            "oklch(0.74 0.11 200) oklch(0.74 0.11 var(--hue-accent) / 0.55) oklch(74% 0.11 200deg)",
            &hues,
        )
        .unwrap();
        let colors = rgba8(&v);
        assert_eq!(colors[0], [0x3e, 0xbf, 0xc6, 255]);
        assert_eq!(colors[1], [0x3e, 0xbf, 0xc6, 140]);
        assert_eq!(colors[2], colors[0]);
        assert!(Value::parse("oklch(0.5 0.1 var(--hue-nope))", &hues).is_err());
        assert_eq!(
            v.to_string(),
            "oklch(0.74 0.11 200) rgb(62 191 198 / 0.55) oklch(74% 0.11 200deg)",
            "a hue variable prints as the colour it stood for"
        );
    }

    #[test]
    fn colours_inside_gradients_and_shadows() {
        let text = "linear-gradient(180deg, rgba(38,44,50,0.96), #15191d 55%), \
                    inset 0 1px 0 rgba(255,255,255,0.06), 0 0 6px var(--warn-soft)";
        let v = parse(text);
        assert_eq!(v.colors().count(), 3);
        assert_eq!(
            v.lengths().collect::<Vec<_>>(),
            [(1.0, Unit::Px), (6.0, Unit::Px)]
        );
        assert_eq!(v.to_string(), text, "an untouched value prints as written");
    }

    #[test]
    fn rewriting_changes_only_what_moved() {
        let mut v = parse("0 1px 2px #000, 0 0 0 1px rgba(62,191,198,0.5)");
        v.map_colors(|c| if c[3] < 1.0 { [1.0, 0.0, 0.0, c[3]] } else { c });
        v.map_lengths(|px, _| if px == 2.0 { 3.0 } else { px });
        assert_eq!(
            v.to_string(),
            "0 1px 3px #000, 0 0 0 1px rgb(255 0 0 / 0.5)"
        );
        let mut opaque = parse("#123456");
        opaque.map_colors(|_| [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(opaque.to_string(), "#ffffff");
    }

    #[test]
    fn identifiers_numbers_and_units_stay_text() {
        let text =
            "var(--key-face) -3px .5em 160deg 55% 220ms cubic-bezier(.2,.8,.2,1) -webkit-box";
        let mut v = parse(text);
        assert_eq!(
            v.lengths().collect::<Vec<_>>(),
            [(-3.0, Unit::Px), (0.5, Unit::Em)]
        );
        assert_eq!(v.colors().count(), 0);
        assert_eq!(v.to_string(), text);
        v.map_lengths(|value, unit| if unit == Unit::Em { 0.25 } else { value });
        assert_eq!(
            v.to_string(),
            "var(--key-face) -3px 0.25em 160deg 55% 220ms cubic-bezier(.2,.8,.2,1) -webkit-box"
        );
        assert!(parse("var(--a) solid none").is_text());
        assert!(!parse("1px solid var(--a)").is_text());
    }

    #[test]
    fn malformed_colours_are_errors() {
        assert!(Value::parse("#12345", &no_hues).is_err());
        assert!(Value::parse("rgb(1 2)", &no_hues).is_err());
        assert!(Value::parse("oklch(0.5 0.1 200", &no_hues).is_err());
    }
}
