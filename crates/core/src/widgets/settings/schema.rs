use crate::widgets::binding::Binding;

/// Everything a [`SettingsWindow`](crate::SettingsWindow) offers, as data:
/// tabs holding pages holding sections holding settings.
///
/// The schema is usually a `static`, built with the `const` constructors on
/// each part:
///
/// ```
/// use wgpu_gameui::{Setting, SettingsPage, SettingsSchema, SettingsSection, SettingsTab};
///
/// static VIDEO: &[Setting] = &[
///     Setting::toggle("video.vsync", "VSync", true).describe("Wait for the display."),
///     Setting::slider("video.gamma", "Gamma", 1.0, 0.5, 2.0).decimals(2),
/// ];
/// static SCHEMA: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
///     "game",
///     "Game",
///     &[SettingsPage::new("video", "Video", &[SettingsSection::new("Display", VIDEO)])],
/// )]);
/// assert!(SCHEMA.validate().is_ok());
/// ```
///
/// A schema with one tab draws no tab strip, and a schema with one page in
/// all draws no page list, so a plain options screen is the same schema with
/// a single tab and page. (A one-page tab beside other tabs keeps its list,
/// so the search field stays in reach.)
#[derive(Clone, Copy, Debug)]
pub struct SettingsSchema<'a> {
    /// The tabs, in the order the strip shows them.
    pub tabs: &'a [SettingsTab<'a>],
}

impl<'a> SettingsSchema<'a> {
    /// A schema of `tabs`.
    pub const fn new(tabs: &'a [SettingsTab<'a>]) -> Self {
        Self { tabs }
    }

    /// Every setting, in schema order.
    pub fn settings(&self) -> impl Iterator<Item = &'a Setting<'a>> + 'a {
        self.tabs
            .iter()
            .flat_map(|tab| tab.pages)
            .flat_map(|page| page.settings())
    }

    /// The setting `key` names.
    pub fn setting(&self, key: &str) -> Option<&'a Setting<'a>> {
        self.settings().find(|setting| setting.key == key)
    }

    /// Where the page `page_id` sits: `(tab index, page index)`.
    pub fn page_position(&self, page_id: &str) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(t, tab)| {
            tab.pages
                .iter()
                .position(|page| page.id == page_id)
                .map(|p| (t, p))
        })
    }

    /// Check the schema the way a test would: every setting has a key of
    /// its own, a default its kind can hold, and a range that holds its
    /// default. Returns the first problem found.
    pub fn validate(&self) -> Result<(), String> {
        let mut seen: Vec<&str> = Vec::new();
        for setting in self.settings() {
            if setting.key.is_empty() {
                return Err(format!("\"{}\" has no key", setting.label));
            }
            if seen.contains(&setting.key) {
                return Err(format!("{} is in the schema twice", setting.key));
            }
            seen.push(setting.key);
            if !setting.default_fits() {
                return Err(format!("{}'s default does not fit its kind", setting.key));
            }
        }
        let mut pages: Vec<&str> = Vec::new();
        for page in self.tabs.iter().flat_map(|tab| tab.pages) {
            if pages.contains(&page.id) {
                return Err(format!("page {} is in the schema twice", page.id));
            }
            pages.push(page.id);
        }
        Ok(())
    }
}

/// One tab of a [`SettingsSchema`].
#[derive(Clone, Copy, Debug)]
pub struct SettingsTab<'a> {
    /// Unique across the schema's tabs.
    pub id: &'a str,
    /// What the tab strip shows.
    pub label: &'a str,
    /// The tab's pages, in the order the page list shows them.
    pub pages: &'a [SettingsPage<'a>],
}

impl<'a> SettingsTab<'a> {
    /// A tab of `pages`.
    pub const fn new(id: &'a str, label: &'a str, pages: &'a [SettingsPage<'a>]) -> Self {
        Self { id, label, pages }
    }
}

/// One page of a [`SettingsTab`]: a list of sections, rows the caller draws
/// itself ([`custom`](Self::custom)), or sections with the caller's rows
/// after them ([`custom_rows`](Self::custom_rows)).
#[derive(Clone, Copy, Debug)]
pub struct SettingsPage<'a> {
    /// Unique across the schema.
    pub id: &'a str,
    /// What the page list and the page's header show.
    pub label: &'a str,
    /// The mark beside the label in the page list; empty for none.
    pub glyph: &'a str,
    /// The page's sections; empty for a custom page.
    pub sections: &'a [SettingsSection<'a>],
    /// The caller's tag for the rows [`SettingsHooks`](crate::SettingsHooks)
    /// draws, after the sections.
    pub custom: Option<u32>,
}

impl<'a> SettingsPage<'a> {
    /// A page of `sections`.
    pub const fn new(id: &'a str, label: &'a str, sections: &'a [SettingsSection<'a>]) -> Self {
        Self {
            id,
            label,
            glyph: "",
            sections,
            custom: None,
        }
    }

    /// A page the caller draws, known to its hooks by `tag`.
    pub const fn custom(id: &'a str, label: &'a str, tag: u32) -> Self {
        Self {
            id,
            label,
            glyph: "",
            sections: &[],
            custom: Some(tag),
        }
    }

    /// Follow the sections with rows the caller draws, known to its hooks by
    /// `tag`. The page's changed count, search and Restore Defaults cover
    /// both.
    pub const fn custom_rows(mut self, tag: u32) -> Self {
        self.custom = Some(tag);
        self
    }

    /// Show `glyph` beside the label in the page list.
    pub const fn glyph(mut self, glyph: &'a str) -> Self {
        self.glyph = glyph;
        self
    }

    /// Every setting on the page, in order.
    pub fn settings(&self) -> impl Iterator<Item = &'a Setting<'a>> + 'a {
        self.sections.iter().flat_map(|section| section.settings)
    }
}

/// A titled group of settings on a page, drawn under a
/// [`SettingSection`](super::SettingSection) head. An empty title draws no
/// head, and so no description either.
#[derive(Clone, Copy, Debug)]
pub struct SettingsSection<'a> {
    /// The strip above the rows.
    pub title: &'a str,
    /// The sentence under the strip; empty for none.
    pub description: &'a str,
    /// The rows, in order.
    pub settings: &'a [Setting<'a>],
}

impl<'a> SettingsSection<'a> {
    /// A section of `settings` under `title`.
    pub const fn new(title: &'a str, settings: &'a [Setting<'a>]) -> Self {
        Self {
            title,
            description: "",
            settings,
        }
    }

    /// Put `text` under the section's strip.
    pub const fn describe(mut self, text: &'a str) -> Self {
        self.description = text;
        self
    }

    /// The head the view draws for this section.
    pub(super) fn head(&self) -> super::SettingSection<'a> {
        super::SettingSection::new(self.title).describe(self.description)
    }
}

/// One option of a [`SettingKind::Choice`] or [`SettingKind::Dropdown`]:
/// what is stored, and what is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingOption<'a> {
    /// What is stored.
    pub value: &'a str,
    /// What is shown.
    pub label: &'a str,
}

impl<'a> SettingOption<'a> {
    /// An option storing `value`, shown as `label`.
    pub const fn new(value: &'a str, label: &'a str) -> Self {
        Self { value, label }
    }
}

/// A setting's type, which decides the control drawn for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingKind<'a> {
    /// A line of text.
    Text {
        /// Shown while the field is empty.
        placeholder: &'a str,
        /// Drawn in the mono face: a path, a handle, an identifier.
        mono: bool,
        /// Masked as bullets (`•`) while storing plaintext: a password or secret.
        masked: bool,
    },
    /// On or off.
    Toggle,
    /// A number typed or stepped.
    Number {
        /// The smallest value kept.
        min: f64,
        /// The largest value kept.
        max: f64,
        /// How far an arrow key or a scroll moves it.
        step: f64,
        /// Decimals the value is kept to.
        decimals: u8,
        /// Shown after the value ("ms", "%"); empty for none.
        unit: &'a str,
    },
    /// A number dragged.
    Slider {
        /// The value at the left end.
        min: f64,
        /// The value at the right end.
        max: f64,
        /// Decimals the value is kept to.
        decimals: u8,
        /// Shown after the readout; empty for none.
        unit: &'a str,
    },
    /// One of a few, all shown at once as a segmented strip.
    Choice(&'a [SettingOption<'a>]),
    /// One of a list, in a dropdown.
    Dropdown(&'a [SettingOption<'a>]),
    /// One of a list only known at runtime: the options come from
    /// [`SettingsHooks::options`](crate::SettingsHooks::options) with this tag.
    DropdownFrom(u32),
    /// A rebindable control: key, mouse button or pad button.
    Binding,
    /// A button with no value; pressing it is reported as activated.
    Action {
        /// What the button says ("Reset all", "Open folder").
        caption: &'a str,
    },
    /// A path on disk: a mono field, with a browse key after it whose press
    /// is reported as [`SettingsOutput::browse`](crate::SettingsOutput::browse)
    /// so the app can open its own file picker.
    Path {
        /// Whether it names a file or a folder.
        kind: PathKind,
        /// Shown while the field is empty.
        placeholder: &'a str,
        /// The file extensions a picker should offer, without dots (`"ics"`);
        /// empty for any.
        accept: &'a [&'a str],
    },
}

/// What a [`Path`](SettingKind::Path) setting names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// A file.
    File,
    /// A folder.
    Folder,
}

/// A setting's default, as the schema states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingDefault<'a> {
    /// For text, choices and dropdowns (an option's value).
    Text(&'a str),
    /// For a toggle.
    Flag(bool),
    /// For a number or slider.
    Number(f64),
    /// For a binding.
    Binding(Binding),
    /// An [`Action`](SettingKind::Action) has no value.
    None,
}

/// One thing that can be set.
#[derive(Clone, Copy, Debug)]
pub struct Setting<'a> {
    /// How it is addressed in code and in the app's file: `video.vsync`.
    /// Unique across the schema.
    pub key: &'a str,
    /// The row's label.
    pub label: &'a str,
    /// Which control the row draws, and what it stores.
    pub kind: SettingKind<'a>,
    /// The value it starts at and resets to.
    pub default: SettingDefault<'a>,
    /// The sentence under the label; empty when the label says it all.
    pub description: &'a str,
    /// Words that should find this setting in a search although they are
    /// not in its label or description.
    pub keywords: &'a [&'a str],
}

impl<'a> Setting<'a> {
    const fn with(
        key: &'a str,
        label: &'a str,
        kind: SettingKind<'a>,
        default: SettingDefault<'a>,
    ) -> Self {
        Self {
            key,
            label,
            kind,
            default,
            description: "",
            keywords: &[],
        }
    }

    /// A line of text.
    pub const fn text(key: &'a str, label: &'a str, default: &'a str) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Text {
                placeholder: "",
                mono: false,
                masked: false,
            },
            SettingDefault::Text(default),
        )
    }

    /// An on/off switch.
    pub const fn toggle(key: &'a str, label: &'a str, default: bool) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Toggle,
            SettingDefault::Flag(default),
        )
    }

    /// A number typed or stepped by `step`, kept to whole numbers until
    /// [`decimals`](Self::decimals) says otherwise.
    pub const fn number(
        key: &'a str,
        label: &'a str,
        default: f64,
        min: f64,
        max: f64,
        step: f64,
    ) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Number {
                min,
                max,
                step,
                decimals: 0,
                unit: "",
            },
            SettingDefault::Number(default),
        )
    }

    /// A number dragged between `min` and `max`, kept to whole numbers until
    /// [`decimals`](Self::decimals) says otherwise.
    pub const fn slider(key: &'a str, label: &'a str, default: f64, min: f64, max: f64) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Slider {
                min,
                max,
                decimals: 0,
                unit: "",
            },
            SettingDefault::Number(default),
        )
    }

    /// One of `options`, shown at once as a segmented strip. `default` is an
    /// option's value.
    pub const fn choice(
        key: &'a str,
        label: &'a str,
        default: &'a str,
        options: &'a [SettingOption<'a>],
    ) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Choice(options),
            SettingDefault::Text(default),
        )
    }

    /// One of `options`, in a dropdown. `default` is an option's value.
    pub const fn dropdown(
        key: &'a str,
        label: &'a str,
        default: &'a str,
        options: &'a [SettingOption<'a>],
    ) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Dropdown(options),
            SettingDefault::Text(default),
        )
    }

    /// One of a list the caller's hooks supply under `tag` each frame.
    pub const fn dropdown_from(key: &'a str, label: &'a str, default: &'a str, tag: u32) -> Self {
        Self::with(
            key,
            label,
            SettingKind::DropdownFrom(tag),
            SettingDefault::Text(default),
        )
    }

    /// A rebindable control.
    pub const fn binding(key: &'a str, label: &'a str, default: Binding) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Binding,
            SettingDefault::Binding(default),
        )
    }

    /// A button row captioned `caption` beside `label`; pressing it is
    /// reported, nothing is stored.
    pub const fn action(key: &'a str, label: &'a str, caption: &'a str) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Action { caption },
            SettingDefault::None,
        )
    }

    /// A path to a file, typed or picked.
    pub const fn file(key: &'a str, label: &'a str, default: &'a str) -> Self {
        Self::path(key, label, default, PathKind::File)
    }

    /// A path to a folder, typed or picked.
    pub const fn folder(key: &'a str, label: &'a str, default: &'a str) -> Self {
        Self::path(key, label, default, PathKind::Folder)
    }

    const fn path(key: &'a str, label: &'a str, default: &'a str, kind: PathKind) -> Self {
        Self::with(
            key,
            label,
            SettingKind::Path {
                kind,
                placeholder: "",
                accept: &[],
            },
            SettingDefault::Text(default),
        )
    }

    /// Set the sentence drawn under the label.
    pub const fn describe(mut self, description: &'a str) -> Self {
        self.description = description;
        self
    }

    /// Extra words a search should find this setting by.
    pub const fn keywords(mut self, keywords: &'a [&'a str]) -> Self {
        self.keywords = keywords;
        self
    }

    /// Placeholder text for a [`Text`](SettingKind::Text) or
    /// [`Path`](SettingKind::Path) setting; no effect on other kinds.
    pub const fn placeholder(mut self, placeholder: &'a str) -> Self {
        match &mut self.kind {
            SettingKind::Text { placeholder: p, .. } | SettingKind::Path { placeholder: p, .. } => {
                *p = placeholder
            }
            _ => {}
        }
        self
    }

    /// The extensions a [`Path`](SettingKind::Path) picker should offer,
    /// without dots; no effect on other kinds.
    pub const fn accept(mut self, accept: &'a [&'a str]) -> Self {
        if let SettingKind::Path { accept: a, .. } = &mut self.kind {
            *a = accept;
        }
        self
    }

    /// Draw a [`Text`](SettingKind::Text) setting in the mono face; no effect
    /// on other kinds.
    pub const fn mono(mut self) -> Self {
        if let SettingKind::Text { mono, .. } = &mut self.kind {
            *mono = true;
        }
        self
    }

    /// Mask a [`Text`](SettingKind::Text) setting's characters as bullets
    /// (`•`) while storing the real plaintext; no effect on other kinds.
    pub const fn masked(mut self) -> Self {
        if let SettingKind::Text { masked, .. } = &mut self.kind {
            *masked = true;
        }
        self
    }

    /// Keep a number or slider to `decimals` places; no effect on other kinds.
    pub const fn decimals(mut self, decimals: u8) -> Self {
        match &mut self.kind {
            SettingKind::Number { decimals: d, .. } | SettingKind::Slider { decimals: d, .. } => {
                *d = decimals
            }
            _ => {}
        }
        self
    }

    /// Show `unit` after a number or slider's value; no effect on other kinds.
    pub const fn unit(mut self, unit: &'a str) -> Self {
        match &mut self.kind {
            SettingKind::Number { unit: u, .. } | SettingKind::Slider { unit: u, .. } => *u = unit,
            _ => {}
        }
        self
    }

    /// Whether `query` (already lowercase and trimmed) names this setting.
    /// Label, description, key and keywords are all searched.
    pub fn matches(&self, query: &str) -> bool {
        let field = |text: &str| text.to_lowercase().contains(query);
        field(self.label)
            || field(self.description)
            || field(self.key)
            || self.keywords.iter().any(|word| field(word))
    }

    /// Whether this setting stores a value ([`Action`](SettingKind::Action)
    /// does not).
    pub fn has_value(&self) -> bool {
        !matches!(self.kind, SettingKind::Action { .. })
    }

    /// The options a static choice or dropdown offers; `None` for any other
    /// kind, including [`DropdownFrom`](SettingKind::DropdownFrom).
    pub fn options(&self) -> Option<&'a [SettingOption<'a>]> {
        match self.kind {
            SettingKind::Choice(options) | SettingKind::Dropdown(options) => Some(options),
            _ => None,
        }
    }

    /// The `(min, max, decimals)` a number or slider is kept within.
    pub fn range(&self) -> Option<(f64, f64, u8)> {
        match self.kind {
            SettingKind::Number {
                min, max, decimals, ..
            }
            | SettingKind::Slider {
                min, max, decimals, ..
            } => Some((min, max, decimals)),
            _ => None,
        }
    }

    /// Whether the default has the type the kind stores, lies in its range,
    /// and is one of its options.
    pub fn default_fits(&self) -> bool {
        match (self.kind, self.default) {
            (
                SettingKind::Text { .. } | SettingKind::Path { .. } | SettingKind::DropdownFrom(_),
                SettingDefault::Text(_),
            ) => true,
            (
                SettingKind::Choice(options) | SettingKind::Dropdown(options),
                SettingDefault::Text(value),
            ) => options.iter().any(|option| option.value == value),
            (SettingKind::Toggle, SettingDefault::Flag(_)) => true,
            (
                SettingKind::Number { min, max, .. } | SettingKind::Slider { min, max, .. },
                SettingDefault::Number(n),
            ) => min <= max && (min..=max).contains(&n),
            (SettingKind::Binding, SettingDefault::Binding(_)) => true,
            (SettingKind::Action { .. }, SettingDefault::None) => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::binding::KeyCode;

    const QUALITY: &[SettingOption] = &[
        SettingOption::new("low", "Low"),
        SettingOption::new("high", "High"),
    ];
    static VIDEO: &[Setting] = &[
        Setting::toggle("video.vsync", "VSync", true)
            .describe("Wait for the display before showing a frame.")
            .keywords(&["tearing"]),
        Setting::slider("video.gamma", "Gamma", 1.0, 0.5, 2.0).decimals(2),
        Setting::choice("video.quality", "Quality", "high", QUALITY),
    ];
    static CONTROLS: &[Setting] = &[
        Setting::binding("input.jump", "Jump", Binding::Key(KeyCode::Space)),
        Setting::action("input.reset", "Key bindings", "Reset all"),
    ];
    static SCHEMA: SettingsSchema = SettingsSchema::new(&[
        SettingsTab::new(
            "game",
            "Game",
            &[SettingsPage::new(
                "video",
                "Video",
                &[SettingsSection::new("Display", VIDEO)],
            )],
        ),
        SettingsTab::new(
            "input",
            "Input",
            &[
                SettingsPage::new("keys", "Keys", &[SettingsSection::new("", CONTROLS)]),
                SettingsPage::custom("pads", "Gamepads", 7),
            ],
        ),
    ]);

    #[test]
    fn a_well_formed_schema_validates() {
        assert_eq!(SCHEMA.validate(), Ok(()));
        assert_eq!(SCHEMA.settings().count(), 5);
    }

    #[test]
    fn settings_are_found_by_key_and_pages_by_id() {
        assert_eq!(
            SCHEMA.setting("video.gamma").map(|s| s.label),
            Some("Gamma")
        );
        assert!(SCHEMA.setting("video.nonesuch").is_none());
        assert_eq!(SCHEMA.page_position("pads"), Some((1, 1)));
        assert_eq!(SCHEMA.page_position("nope"), None);
    }

    #[test]
    fn a_key_used_twice_is_reported() {
        static TWICE: &[Setting] = &[
            Setting::toggle("a", "A", true),
            Setting::toggle("a", "A again", false),
        ];
        static SCHEMA: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
            "t",
            "T",
            &[SettingsPage::new(
                "p",
                "P",
                &[SettingsSection::new("", TWICE)],
            )],
        )]);
        assert_eq!(SCHEMA.validate(), Err("a is in the schema twice".into()));
    }

    #[test]
    fn a_default_outside_its_kind_is_reported() {
        assert!(!Setting::slider("s", "S", 3.0, 0.0, 1.0).default_fits());
        assert!(!Setting::choice("c", "C", "medium", QUALITY).default_fits());
        assert!(Setting::choice("c", "C", "low", QUALITY).default_fits());
        assert!(Setting::action("a", "A", "Go").default_fits());
        let mut wrong = Setting::toggle("t", "T", true);
        wrong.default = SettingDefault::Number(1.0);
        assert!(!wrong.default_fits());
    }

    #[test]
    fn modifiers_only_touch_the_kinds_they_belong_to() {
        let text = Setting::text("t", "T", "")
            .placeholder("name")
            .mono()
            .masked();
        assert_eq!(
            text.kind,
            SettingKind::Text {
                placeholder: "name",
                mono: true,
                masked: true,
            }
        );
        let reverse = Setting::text("t2", "T2", "").masked().mono();
        assert_eq!(
            reverse.kind,
            SettingKind::Text {
                placeholder: "",
                mono: true,
                masked: true,
            }
        );
        let toggle = Setting::toggle("t", "T", true)
            .decimals(3)
            .unit("ms")
            .mono()
            .masked();
        assert_eq!(toggle.kind, SettingKind::Toggle);
        let number = Setting::number("n", "N", 5.0, 0.0, 10.0, 0.5)
            .decimals(1)
            .unit("ms");
        assert_eq!(number.range(), Some((0.0, 10.0, 1)));
        assert!(matches!(
            number.kind,
            SettingKind::Number {
                unit: "ms",
                step: 0.5,
                ..
            }
        ));
    }

    #[test]
    fn a_path_is_a_file_or_a_folder_with_what_it_takes() {
        let file = Setting::file("cal.file", "File", "")
            .placeholder("/path/to/calendar.ics")
            .accept(&["ics"]);
        assert_eq!(
            file.kind,
            SettingKind::Path {
                kind: PathKind::File,
                placeholder: "/path/to/calendar.ics",
                accept: &["ics"],
            }
        );
        assert!(file.default_fits());
        let folder = Setting::folder("logs", "Logs", "~/logs");
        assert_eq!(
            folder.kind,
            SettingKind::Path {
                kind: PathKind::Folder,
                placeholder: "",
                accept: &[],
            }
        );
        // `accept` belongs to paths alone.
        let toggle = Setting::toggle("t", "T", true).accept(&["ics"]);
        assert_eq!(toggle.kind, SettingKind::Toggle);
    }

    #[test]
    fn a_search_finds_a_setting_by_anything_written_about_it() {
        let vsync = SCHEMA.setting("video.vsync").unwrap();
        assert!(vsync.matches("vsync"), "by label");
        assert!(vsync.matches("display"), "by description");
        assert!(vsync.matches("video."), "by key");
        assert!(vsync.matches("tearing"), "by keyword");
        assert!(!vsync.matches("gamma"));
    }
}
