//! The page that browses the images, and `coverage.json`.

use super::*;

/// One theme's images on the gallery index page.
pub(super) struct ThemeImages {
    /// [`GalleryTheme::dir`]: the images' directory, relative to the page.
    pub(super) dir: &'static str,
    pub(super) label: String,
    pub(super) entries: Vec<IndexEntry>,
}

impl ThemeImages {
    /// This theme's image of the section `component` in `category`.
    fn entry(&self, category: Category, component: &str) -> Option<&IndexEntry> {
        self.entries
            .iter()
            .find(|e| e.category == category && e.component == component)
    }
}

/// One section on the gallery index page, with its images in one theme.
pub(super) struct IndexEntry {
    pub(super) category: Category,
    pub(super) component: &'static str,
    pub(super) subtitle: &'static str,
    /// The Forge components (manifest ids) the section claims: its own, if
    /// Forge has it, and any it claims with [`Flow::claim`].
    pub(super) forge_ids: Vec<String>,
    /// Section image path, relative to its theme's directory.
    pub(super) file: String,
    /// Section image size in pixels.
    pub(super) size: (u32, u32),
    pub(super) cells: Vec<IndexCell>,
}

/// One cell image on the gallery index page, in one theme.
pub(super) struct IndexCell {
    pub(super) label: String,
    /// Path relative to its theme's directory; the same in every theme.
    pub(super) file: String,
    /// Image size in pixels.
    pub(super) size: (u32, u32),
}

/// Write one image in every theme into `out`: a figure per theme, each
/// hidden unless its theme is the one shown (or all are, side by side).
/// `image` finds a theme's file and size; a theme that didn't draw it gets a
/// note instead.
pub(super) fn theme_figures<'t>(
    out: &mut String,
    themes: &'t [ThemeImages],
    alt: &str,
    image: impl Fn(&'t ThemeImages) -> Option<(&'t str, (u32, u32))>,
) {
    use std::fmt::Write as _;
    out.push_str(r#"<div class="themes">"#);
    for theme in themes {
        let (dir, label) = (theme.dir, html_escape(&theme.label));
        match image(theme) {
            Some((file, (w, h))) => writeln!(
                out,
                r#"<figure class="t t-{dir}"><img src="{dir}/{file}" loading="lazy" style="--w:{w};--h:{h}" alt="{alt} · {label}"><figcaption class="theme-name">{label}</figcaption></figure>"#
            ),
            None => writeln!(
                out,
                r#"<figure class="t t-{dir}"><p class="absent">Not drawn in {label}</p></figure>"#
            ),
        }
        .unwrap();
    }
    out.push_str("</div>\n");
}

/// Escape text for HTML element content and quoted attribute values.
pub(super) fn html_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// A self-contained page for browsing the gallery. On the left, a
/// filterable list of the groups and their components, with Forge's missing
/// ones greyed out, and the theme to show; on the right, each component's
/// section image with its cell images (folded), at a chosen pixel zoom. The
/// first theme's sections make the list.
pub(super) fn gallery_index_html(themes: &[ThemeImages]) -> String {
    use std::fmt::Write as _;

    let entries = &themes[0].entries;
    let claimed: std::collections::HashSet<&str> = entries
        .iter()
        .flat_map(|e| e.forge_ids.iter().map(String::as_str))
        .collect();
    // The gallery's own Foundations first, then every Forge category (whether
    // the gallery has a section in it or not), then Engine.
    let groups = std::iter::once(Category::Foundations.name())
        .chain(FORGE.categories.iter().map(String::as_str))
        .chain(std::iter::once(Category::Engine.name()));
    let mut nav = String::new();
    let mut body = String::new();
    let mut missing_total = Vec::new();
    for g in groups {
        let forge: Vec<&str> = FORGE.in_category(g).map(|c| c.name.as_str()).collect();
        let mut in_group: Vec<&IndexEntry> =
            entries.iter().filter(|e| e.category.name() == g).collect();
        // Forge's components in Forge's order, then gameui's own by name.
        in_group.sort_by_key(|e| {
            let forge_index = forge.iter().position(|name| *name == e.component);
            (forge_index.unwrap_or(usize::MAX), e.component)
        });
        let missing: Vec<&str> = FORGE
            .in_category(g)
            .filter(|c| !claimed.contains(c.id.as_str()))
            .map(|c| c.name.as_str())
            .collect();
        if in_group.is_empty() && missing.is_empty() {
            continue;
        }
        missing_total.extend(missing.iter().map(|name| (g, *name)));

        let count = if forge.is_empty() {
            in_group.len().to_string()
        } else {
            format!("{} / {}", forge.len() - missing.len(), forge.len())
        };
        writeln!(
            nav,
            r##"<div class="group"><h3><a href="#{g}">{g}</a> <span class="count">{count}</span></h3><ul>"##
        )
        .unwrap();
        writeln!(body, r#"<div class="group" id="{g}"><h2>{g}</h2>"#).unwrap();
        for entry in &in_group {
            let c = entry.component;
            let id = format!("{g}-{c}");
            let own = !forge.is_empty() && !forge.contains(&c);
            let tag = if own {
                r#" <span class="tag">not in Forge</span>"#
            } else {
                ""
            };
            writeln!(nav, r##"<li><a href="#{id}">{c}</a>{tag}</li>"##).unwrap();

            let mut search = format!("{g} {c} {}", entry.subtitle);
            for cell in &entry.cells {
                search.push(' ');
                search.push_str(&cell.label);
            }
            let search = html_escape(&search);
            let subtitle = html_escape(entry.subtitle);
            writeln!(
                body,
                r##"<section id="{id}" data-search="{search}">
<h3><a href="#{id}">{c}</a> <span class="subtitle">{subtitle}</span>{tag}</h3>"##
            )
            .unwrap();
            theme_figures(&mut body, themes, c, |theme| {
                theme
                    .entry(entry.category, c)
                    .map(|e| (e.file.as_str(), e.size))
            });
            if !entry.cells.is_empty() {
                writeln!(
                    body,
                    "<details><summary>{} cells</summary><div class=\"grid\">",
                    entry.cells.len()
                )
                .unwrap();
                for cell in &entry.cells {
                    let label = html_escape(&cell.label);
                    body.push_str("<figure>");
                    theme_figures(&mut body, themes, &label, |theme| {
                        let cells = &theme.entry(entry.category, c)?.cells;
                        let same = cells.iter().find(|other| other.file == cell.file)?;
                        Some((same.file.as_str(), same.size))
                    });
                    writeln!(body, "<figcaption>{label}</figcaption></figure>").unwrap();
                }
                body.push_str("</div></details>\n");
            }
            body.push_str("</section>\n");
        }
        for name in &missing {
            writeln!(nav, r#"<li class="missing">{name}</li>"#).unwrap();
        }
        if !missing.is_empty() {
            writeln!(
                body,
                r#"<p class="missing">Missing Forge components: {}</p>"#,
                missing.join(", ")
            )
            .unwrap();
        }
        nav.push_str("</ul></div>\n");
        body.push_str("</div>\n");
    }

    let forge_total = FORGE.components.len();
    let covered = forge_total - missing_total.len();
    let missing_list = missing_total
        .iter()
        .map(|(g, name)| format!(r##"<a href="#{g}">{g}</a>/{name}"##))
        .collect::<Vec<_>>()
        .join(", ");
    let summary = format!(
        r#"<p class="summary">Forge coverage: <b>{covered} of {forge_total}</b> components. Missing: {missing_list}</p>"#
    );

    // One theme shows at a time, or all of them side by side.
    let mut theme_options = String::new();
    let mut theme_css = String::new();
    for theme in themes {
        let (dir, label) = (theme.dir, html_escape(&theme.label));
        writeln!(
            theme_options,
            r#"<option value="{dir}">Theme: {label}</option>"#
        )
        .unwrap();
        writeln!(
            theme_css,
            r#"body[data-theme="{dir}"] .t:not(.t-{dir}) {{ display: none; }}"#
        )
        .unwrap();
    }
    if themes.len() > 1 {
        theme_options.push_str(r#"<option value="all">Themes side by side</option>"#);
    }
    let theme_dirs = themes
        .iter()
        .map(|theme| format!("\"{}\"", theme.dir))
        .collect::<Vec<_>>()
        .join(", ");
    let first_dir = themes[0].dir;

    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>wgpu-gameui widget gallery</title>
<style>
:root {{ --zoom: 1; color-scheme: dark; }}
body {{ margin: 0; display: flex; background: #0b0d10; color: #c8d0d8;
  font: 13px/1.4 system-ui, sans-serif; }}
nav {{ position: sticky; top: 0; height: 100vh; overflow-y: auto; flex: none;
  width: 280px; padding: 12px; box-sizing: border-box; border-right: 1px solid #222; }}
nav input, nav select {{ width: 100%; box-sizing: border-box; margin-bottom: 8px; }}
nav h3 {{ font-size: 12px; margin: 12px 0 2px; text-transform: uppercase; letter-spacing: 0.08em; }}
nav h3 a {{ color: #c8d0d8; text-decoration: none; }}
nav ul {{ list-style: none; margin: 0; padding: 0; }}
nav li {{ display: flex; align-items: baseline; gap: 6px; }}
nav li a {{ padding: 1px 4px; color: #9ab; text-decoration: none; }}
nav li a:hover {{ background: #1a1f25; color: #def; }}
nav li.missing {{ padding: 1px 4px; color: #5a636c; text-decoration: line-through; }}
.count {{ color: #6a737b; font-weight: normal; letter-spacing: 0; }}
.tag {{ font-size: 10px; color: #8a7a55; border: 1px solid #4a4030; border-radius: 3px;
  padding: 0 4px; font-weight: normal; }}
main {{ flex: 1; padding: 12px 24px; min-width: 0; }}
.summary {{ color: #9ab; margin: 0 0 16px; }}
.summary a {{ color: #9ab; }}
h2 {{ font-size: 13px; margin: 24px 0 12px; padding-bottom: 4px; border-bottom: 1px solid #222;
  text-transform: uppercase; letter-spacing: 0.08em; color: #c8d0d8; scroll-margin-top: 12px; }}
section {{ margin-bottom: 28px; scroll-margin-top: 12px; }}
h3 {{ font-size: 15px; margin: 0 0 8px; }}
h3 a {{ color: #78b4ff; text-decoration: none; }}
.subtitle {{ color: #8a96a3; font-size: 12px; font-weight: normal; }}
p.missing {{ color: #6a737b; }}
main img {{ display: block; image-rendering: pixelated; cursor: zoom-in;
  width: calc(var(--w) * var(--zoom) * 1px); height: calc(var(--h) * var(--zoom) * 1px); }}
#lightbox {{ position: fixed; inset: 0; z-index: 10; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 8px; background: rgb(0 0 0 / 0.88);
  cursor: zoom-out; }}
#lightbox.hidden {{ display: none; }}
#lightbox img {{ image-rendering: pixelated; }}
#lightbox p {{ margin: 0; color: #9ab; }}
details {{ margin-top: 8px; }}
summary {{ cursor: pointer; color: #9ab; }}
.grid {{ display: flex; flex-wrap: wrap; gap: 16px; margin-top: 8px; align-items: flex-start; }}
figure {{ margin: 0; }}
figcaption {{ color: #8a96a3; font-size: 12px; margin-top: 4px; }}
.hidden {{ display: none; }}
.themes {{ display: flex; flex-wrap: wrap; gap: 16px; align-items: flex-start; }}
.themes > figure {{ margin: 0; }}
.theme-name {{ display: none; color: #8a96a3; font-size: 11px; margin-top: 2px; }}
body[data-theme="all"] .theme-name {{ display: block; }}
p.absent {{ margin: 0; color: #6a737b; font-style: italic; }}
{theme_css}</style>
</head>
<body data-theme="{first_dir}">
<nav>
<input id="filter" type="search" placeholder="Filter components" autofocus>
<select id="theme" title="T flips between the themes">
{theme_options}</select>
<select id="zoom">
<option value="1">Zoom 1×</option><option value="2">Zoom 2×</option>
<option value="3">Zoom 3×</option><option value="4">Zoom 4×</option>
</select>
{nav}</nav>
<main>
{summary}
{body}</main>
<div id="lightbox" class="hidden"><img alt=""><p></p></div>
<script>
const filter = document.getElementById("filter");
filter.addEventListener("input", () => {{
  const query = filter.value.toLowerCase();
  for (const section of document.querySelectorAll("main section")) {{
    const hide = !section.dataset.search.toLowerCase().includes(query);
    section.classList.toggle("hidden", hide);
    document.querySelector(`nav a[href="#${{section.id}}"]`).parentElement
      .classList.toggle("hidden", hide);
  }}
  for (const item of document.querySelectorAll("nav li.missing")) {{
    item.classList.toggle("hidden", !item.textContent.toLowerCase().includes(query));
  }}
  // A group with nothing left to show folds away while filtering.
  for (const group of document.querySelectorAll(".group")) {{
    const empty = !group.querySelector("section:not(.hidden), li:not(.hidden)");
    group.classList.toggle("hidden", query !== "" && empty);
  }}
}});
document.getElementById("zoom").addEventListener("change", (event) => {{
  document.documentElement.style.setProperty("--zoom", event.target.value);
}});
// The theme shown, remembered across reloads where the browser lets us. T
// (outside the filter box) flips to the next theme.
const themes = [{theme_dirs}];
const themeSelect = document.getElementById("theme");
function showTheme(theme) {{
  document.body.dataset.theme = theme;
  themeSelect.value = theme;
  try {{ localStorage.setItem("gallery-theme", theme); }} catch {{}}
}}
try {{
  const saved = localStorage.getItem("gallery-theme");
  if (saved && [...themeSelect.options].some((o) => o.value === saved)) showTheme(saved);
}} catch {{}}
themeSelect.addEventListener("change", () => showTheme(themeSelect.value));
document.addEventListener("keydown", (event) => {{
  if (event.key !== "t" && event.key !== "T") return;
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.target.matches("input, select, textarea")) return;
  const at = themes.indexOf(document.body.dataset.theme);
  showTheme(themes[(at + 1) % themes.length]);
}});
// Clicking an image shows it big on this page (never a new tab). It is
// scaled to fit the window: whole-number steps when it fits at 1× or more so
// the pixels stay crisp, shrunk to fit otherwise. Click or Escape closes it.
const lightbox = document.getElementById("lightbox");
const lightboxImg = lightbox.querySelector("img");
const lightboxCaption = lightbox.querySelector("p");
function openLightbox(img) {{
  const w = img.naturalWidth, h = img.naturalHeight;
  let scale = Math.min((innerWidth - 48) / w, (innerHeight - 72) / h);
  if (scale >= 1) scale = Math.floor(scale);
  lightboxImg.src = img.src;
  lightboxImg.style.width = `${{w * scale}}px`;
  lightboxImg.style.height = `${{h * scale}}px`;
  lightboxCaption.textContent = `${{img.alt}} · ${{w}}×${{h}} at ${{Math.round(scale * 100)}}%`;
  lightbox.classList.remove("hidden");
}}
document.querySelector("main").addEventListener("click", (event) => {{
  if (event.target.tagName === "IMG") openLightbox(event.target);
}});
lightbox.addEventListener("click", () => lightbox.classList.add("hidden"));
document.addEventListener("keydown", (event) => {{
  if (event.key === "Escape") lightbox.classList.add("hidden");
}});
</script>
</body>
</html>
"##
    )
}

/// Size of the axis-aligned box around a `size` rect rotated by `angle`, plus
/// 2px for the anti-aliased edge — the cell a rotated sample needs.
pub(super) fn rotated_bounds(size: [f32; 2], angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let (s, c) = (s.abs(), c.abs());
    [
        size[0] * c + size[1] * s + 2.0,
        size[0] * s + size[1] * c + 2.0,
    ]
}

pub(super) fn solid_with_border(
    size: u32,
    fill: [u8; 4],
    border: [u8; 4],
    thickness: u32,
) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let on_border =
                x < thickness || y < thickness || x >= size - thickness || y >= size - thickness;
            let c = if on_border { border } else { fill };
            let idx = ((y * size + x) * 4) as usize;
            out[idx..idx + 4].copy_from_slice(&c);
        }
    }
    out
}

/// The gallery's Forge coverage, for `web/scripts/coverage.ts` to set beside
/// the web gallery's: for every manifest id a section claims, the sections
/// that claim it and their images in every theme (paths relative to the
/// output directory). `manifestDigest` and `gitRev` say which manifest and
/// which source the run drew, so a stale report shows as stale, not as
/// missing components.
pub(super) fn coverage_json(themes: &[ThemeImages], git_rev: &str) -> String {
    let mut ids = serde_json::Map::new();
    for entry in &themes[0].entries {
        let section = format!("{}/{}", entry.category.name(), entry.component);
        let images: Vec<String> = themes
            .iter()
            .filter_map(|theme| {
                let file = &theme.entry(entry.category, entry.component)?.file;
                Some(format!("{}/{file}", theme.dir))
            })
            .collect();
        for id in &entry.forge_ids {
            let slot = ids
                .entry(id.clone())
                .or_insert_with(|| serde_json::json!({ "sections": [], "images": [] }));
            slot["sections"]
                .as_array_mut()
                .unwrap()
                .push(section.clone().into());
            let slot_images = slot["images"].as_array_mut().unwrap();
            slot_images.extend(images.iter().cloned().map(serde_json::Value::from));
        }
    }
    let report = serde_json::json!({
        "manifestDigest": FORGE.digest,
        "gitRev": git_rev,
        "themes": themes.iter().map(|t| t.dir).collect::<Vec<_>>(),
        "ids": ids,
    });
    serde_json::to_string_pretty(&report).unwrap() + "\n"
}

#[test]
pub(super) fn coverage_lists_each_claimed_id_with_its_sections_and_images() {
    let entry = |category, component: &'static str, forge_ids: &[&str]| IndexEntry {
        category,
        component,
        subtitle: "",
        forge_ids: forge_ids.iter().map(|id| (*id).to_owned()).collect(),
        file: format!("{}/{component}.png", category.name()),
        size: (1, 1),
        cells: Vec::new(),
    };
    let theme = |dir| ThemeImages {
        dir,
        label: dir.to_owned(),
        entries: vec![
            entry(Category::Keys, "Key", &["keys/Key"]),
            entry(Category::Keys, "WellChip", &[]),
            entry(Category::Forms, "Checkbox", &["forms/Checkbox", "keys/Key"]),
        ],
    };
    let json = coverage_json(&[theme("overlay"), theme("forge")], "abc123");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["manifestDigest"], FORGE.digest.as_str());
    assert_eq!(report["gitRev"], "abc123");
    assert_eq!(report["themes"], serde_json::json!(["overlay", "forge"]));
    assert_eq!(
        report["ids"]["keys/Key"],
        serde_json::json!({
            "sections": ["keys/Key", "forms/Checkbox"],
            "images": [
                "overlay/keys/Key.png", "forge/keys/Key.png",
                "overlay/forms/Checkbox.png", "forge/forms/Checkbox.png",
            ],
        })
    );
    assert_eq!(
        report["ids"].as_object().unwrap().len(),
        2,
        "WellChip claims nothing"
    );
}

/// The repository's `HEAD` commit, or `"unknown"` outside a git checkout.
pub(super) fn git_rev() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map_or_else(|| "unknown".to_owned(), |rev| rev.trim().to_owned())
}
