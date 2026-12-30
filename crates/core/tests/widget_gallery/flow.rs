//! Where cells go: categories, sections and the wrapping grid.

use super::*;

pub(super) const LABEL_H: f32 = 16.0;
pub(super) const LABEL_SIZE: f32 = 11.0;
/// Rough advance width per character at `LABEL_SIZE`, used so a long label
/// reserves enough horizontal room to not collide with the next cell.
pub(super) const LABEL_CHAR_W: f32 = 6.0;

/// A category of the gallery catalogue. The component categories are the
/// Forge Design System's groups (its `components/<group>/` folders, checked
/// against `forge/manifest.json`); `Foundations` holds type, text and icons,
/// and `Engine` holds rendering and layout machinery Forge has no component
/// for. Add a variant when a section first needs a Forge category that has
/// none yet; the index page lists every Forge category either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Category {
    Foundations,
    Chrome,
    Data,
    Dialogs,
    Editors,
    Feedback,
    Forms,
    Inspector,
    Keys,
    Layout,
    Media,
    Mobile,
    Palette,
    Settings,
    Sidebar,
    Timeline,
    Viewport,
    Windows,
    Engine,
}

impl Category {
    /// Every category, in index-page order.
    const ALL: [Category; 19] = [
        Category::Foundations,
        Category::Chrome,
        Category::Data,
        Category::Dialogs,
        Category::Editors,
        Category::Feedback,
        Category::Forms,
        Category::Inspector,
        Category::Keys,
        Category::Layout,
        Category::Media,
        Category::Mobile,
        Category::Palette,
        Category::Settings,
        Category::Sidebar,
        Category::Timeline,
        Category::Viewport,
        Category::Windows,
        Category::Engine,
    ];

    /// The category's name: its directory under each theme's directory in
    /// `test_output/widget_gallery/`, and (for the component categories)
    /// Forge's folder name.
    pub(super) fn name(self) -> &'static str {
        match self {
            Category::Foundations => "foundations",
            Category::Chrome => "chrome",
            Category::Data => "data",
            Category::Dialogs => "dialogs",
            Category::Editors => "editors",
            Category::Feedback => "feedback",
            Category::Forms => "forms",
            Category::Inspector => "inspector",
            Category::Keys => "keys",
            Category::Layout => "layout",
            Category::Media => "media",
            Category::Mobile => "mobile",
            Category::Palette => "palette",
            Category::Settings => "settings",
            Category::Sidebar => "sidebar",
            Category::Timeline => "timeline",
            Category::Viewport => "viewport",
            Category::Windows => "windows",
            Category::Engine => "engine",
        }
    }
}

/// The Forge components both galleries count coverage against:
/// `forge/manifest.json`, which `pnpm manifest` (in `web/`) generates from the
/// Forge DS snapshot in `forge/upstream/`. See `docs/design/forge-web.md`.
pub(super) struct ForgeManifest {
    /// The sha256 the manifest carries. `coverage.json` records it, so the
    /// coverage report can tell a stale gallery run from a current one.
    pub(super) digest: String,
    /// The DS categories (its `components/<folder>/`s), in manifest order.
    pub(super) categories: Vec<String>,
    /// Every component, in manifest order (by category, then name).
    pub(super) components: Vec<ForgeComponent>,
}

/// One Forge component in the manifest.
pub(super) struct ForgeComponent {
    /// `<category>/<Name>`, e.g. `keys/Key`.
    pub(super) id: String,
    pub(super) name: String,
    pub(super) category: String,
}

impl ForgeManifest {
    fn parse(json: &str) -> Self {
        let value: serde_json::Value =
            serde_json::from_str(json).expect("forge/manifest.json is JSON");
        let text = |v: &serde_json::Value, key: &str| -> String {
            v[key]
                .as_str()
                .unwrap_or_else(|| panic!("forge/manifest.json: `{key}` is not a string in {v}"))
                .to_owned()
        };
        let list = |key: &str| -> &Vec<serde_json::Value> {
            value[key]
                .as_array()
                .unwrap_or_else(|| panic!("forge/manifest.json: `{key}` is not an array"))
        };
        Self {
            digest: text(&value, "digest"),
            categories: list("categories").iter().map(|c| text(c, "id")).collect(),
            components: list("components")
                .iter()
                .map(|c| ForgeComponent {
                    id: text(c, "id"),
                    name: text(c, "name"),
                    category: text(c, "category"),
                })
                .collect(),
        }
    }

    /// Whether `id` (`<category>/<Name>`) is a Forge component.
    pub(super) fn contains(&self, id: &str) -> bool {
        self.components.iter().any(|c| c.id == id)
    }

    /// Forge's components in `category`, in manifest order.
    pub(super) fn in_category<'a>(
        &'a self,
        category: &'a str,
    ) -> impl Iterator<Item = &'a ForgeComponent> {
        self.components
            .iter()
            .filter(move |c| c.category == category)
    }
}

/// The manifest, read at compile time so a regenerated manifest rebuilds the
/// gallery.
pub(super) static FORGE: std::sync::LazyLock<ForgeManifest> = std::sync::LazyLock::new(|| {
    ForgeManifest::parse(include_str!("../../../../forge/manifest.json"))
});

/// A gallery category other than `Foundations` and `Engine` is a Forge DS
/// category, so a section filed under it can claim that category's
/// components and the index page can list the ones still missing.
#[test]
pub(super) fn gallery_categories_are_forge_categories() {
    for category in Category::ALL {
        if matches!(category, Category::Foundations | Category::Engine) {
            continue;
        }
        assert!(
            FORGE.categories.iter().any(|c| c == category.name()),
            "gallery category {:?} is not in forge/manifest.json",
            category.name()
        );
    }
    assert!(
        !FORGE
            .categories
            .iter()
            .any(|c| c == "foundations" || c == "engine"),
        "the gallery's own categories must not collide with Forge's"
    );
}

/// A wrapping grid of labeled preview cells.
///
/// `cell` reserves a `w`×`h` content box, draws its label just above it, and
/// returns the content `Rect`. Cells flow left-to-right and wrap when they run
/// past `max_x`. `section` breaks to a new row and draws a header.
pub(super) struct Flow {
    x0: f32,
    y0: f32,
    max_x: f32,
    cur_x: f32,
    cur_y: f32,
    row_h: f32,
    col_gap: f32,
    row_gap: f32,
    /// Index into `sections` of the section cells go to.
    current_section: Option<usize>,
    pub(super) sections: Vec<GallerySection>,
    pub(super) cells: Vec<GalleryCell>,
}

impl Flow {
    pub(super) fn new(x0: f32, y0: f32, max_x: f32) -> Self {
        Self {
            x0,
            y0,
            max_x,
            cur_x: x0,
            cur_y: y0,
            row_h: 0.0,
            col_gap: 22.0,
            row_gap: 16.0,
            current_section: None,
            sections: Vec::new(),
            cells: Vec::new(),
        }
    }

    /// Break to a new row and draw a section header for one catalogue entry:
    /// `component` in `category`, with an optional one-line `subtitle` (`""`
    /// for none). Use Forge's component name where Forge has the component:
    /// the section then claims the manifest id `<category>/<component>`, and
    /// the index page and `coverage.json` count it as covered. Each
    /// `(category, component)` gets exactly one section. A section that also
    /// shows other Forge components claims them with [`Flow::claim`].
    pub(super) fn section(
        &mut self,
        list: &mut DrawList,
        category: Category,
        component: &'static str,
        subtitle: &'static str,
    ) -> f32 {
        if self.cur_x > self.x0 {
            self.cur_y += self.row_h;
        }
        // Extra gap above a header (except the very first one).
        if self.cur_y > self.y0 {
            self.cur_y += self.row_gap * 1.5;
        }
        self.cur_x = self.x0;
        self.row_h = 0.0;
        let heading = TextBlock::new(component, self.x0, self.cur_y)
            .with_size(15.0)
            .with_color(120, 180, 255);
        let (heading_w, _) = list.measure_block(&heading);
        list.text(heading);
        let tag = if subtitle.is_empty() {
            category.name().to_owned()
        } else {
            format!("{} · {subtitle}", category.name())
        };
        list.text(
            TextBlock::new(tag, self.x0 + heading_w + 10.0, self.cur_y + 3.0)
                .with_size(LABEL_SIZE)
                .with_color(110, 120, 135),
        );
        let section_top = self.cur_y;
        if let Some(previous) = self.sections.last_mut() {
            previous.bottom = section_top - self.row_gap * 1.5;
        }
        self.current_section = Some(self.sections.len());
        self.sections.push(GallerySection {
            category,
            component,
            subtitle,
            claims: Vec::new(),
            top: section_top,
            bottom: section_top,
        });
        self.cur_y += 24.0;
        section_top
    }

    /// Claim the Forge component `id` (`<category>/<Name>`, from
    /// `forge/manifest.json`) for the current section as well as its own: for
    /// a section that shows a Forge component other than the one it is named
    /// after. Several sections may claim one id.
    pub(super) fn claim(&mut self, id: &'static str) {
        assert!(
            FORGE.contains(id),
            "gallery claims {id:?}, which is not in forge/manifest.json"
        );
        let section = self
            .current_section
            .expect("a claim must belong to a section");
        self.sections[section].claims.push(id);
    }

    pub(super) fn finish_sections(&mut self) {
        let bottom = self.bottom();
        if let Some(last) = self.sections.last_mut() {
            last.bottom = bottom;
        }
    }

    /// Reserve a labeled `w`×`h` content cell; returns the content rect.
    pub(super) fn cell(&mut self, list: &mut DrawList, label: &str, w: f32, h: f32) -> Rect {
        // A cell is as wide as its content or its label, whichever is larger,
        // so labels never overlap the neighbouring cell.
        let cell_w = w.max(label.chars().count() as f32 * LABEL_CHAR_W);
        if self.cur_x + cell_w > self.max_x && self.cur_x > self.x0 {
            self.cur_x = self.x0;
            self.cur_y += self.row_h + self.row_gap;
            self.row_h = 0.0;
        }
        list.text(
            TextBlock::new(label, self.cur_x, self.cur_y)
                .with_size(LABEL_SIZE)
                .with_color(150, 160, 180),
        );
        let content = Rect::new(self.cur_x, self.cur_y + LABEL_H, w, h);
        let section = self
            .current_section
            .expect("gallery cells must belong to a section");
        if !label.is_empty() {
            self.cells
                .push(GalleryCell::new(section, label, content, cell_w));
        }
        self.cur_x += cell_w + self.col_gap;
        self.row_h = self.row_h.max(LABEL_H + h);
        content
    }

    /// Reserve at least `content_h` of vertical space (measured from the last
    /// cell's content-rect top) for the current row. Use this for content that
    /// *paints taller than the `cell` rect it was handed* — an open `Dropdown`
    /// overlay or an auto-advancing `UiContext` verb stack — so the following
    /// row starts below it instead of underneath it.
    pub(super) fn reserve(&mut self, content_h: f32) {
        self.row_h = self.row_h.max(LABEL_H + content_h);
        if let Some(cell) = self.cells.last_mut() {
            cell.rect.height = cell.rect.height.max(LABEL_H + content_h);
        }
    }

    /// The y just below all content drawn so far.
    pub(super) fn bottom(&self) -> f32 {
        self.cur_y + self.row_h
    }
}

/// One catalogue entry: a component's section of the canvas.
pub(super) struct GallerySection {
    pub(super) category: Category,
    pub(super) component: &'static str,
    pub(super) subtitle: &'static str,
    /// Forge component ids claimed by [`Flow::claim`], beyond the section's own.
    pub(super) claims: Vec<&'static str>,
    pub(super) top: f32,
    pub(super) bottom: f32,
}

/// One labeled preview cell inside a section.
pub(super) struct GalleryCell {
    /// Index of the section the cell belongs to.
    pub(super) section: usize,
    /// The cell label, as drawn.
    pub(super) label: String,
    pub(super) file_stem: String,
    pub(super) rect: Rect,
}

impl GalleryCell {
    /// `cell_w` is the cell's full width: its content's or its label's,
    /// whichever is wider, so the crop never cuts the label off.
    pub(super) fn new(section: usize, label: &str, content: Rect, cell_w: f32) -> Self {
        Self {
            section,
            label: label.to_owned(),
            file_stem: file_stem(label),
            rect: Rect::new(
                content.x,
                content.y - LABEL_H,
                cell_w,
                content.height + LABEL_H,
            ),
        }
    }
}

/// A lowercase, dash-separated file name for `title`.
pub(super) fn file_stem(title: &str) -> String {
    let mut stem = String::with_capacity(title.len());
    let mut needs_separator = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            if needs_separator && !stem.is_empty() {
                stem.push('-');
            }
            stem.push(ch.to_ascii_lowercase());
            needs_separator = false;
        } else {
            needs_separator = true;
        }
    }
    stem
}
