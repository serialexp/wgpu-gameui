//! The settings panel's sections.

use super::*;

/// The settings view's schema: two tabs, so the strip and the page list show.
pub(super) mod gallery_settings {
    use wgpu_gameui::layout::Rect;
    use wgpu_gameui::{
        Binding, CustomFrame, CustomLayout, CustomPlan, CustomRow, CustomStop, DrawList, FocusId,
        Ink, KeyCode, PageBadge, PageBadgeTone, PlacedRow, Setting, SettingField, SettingList,
        SettingListEditor, SettingListItem, SettingListPart, SettingListState, SettingOption,
        SettingSection, SettingsHooks, SettingsPage, SettingsSchema, SettingsSection, SettingsTab,
        StyleKey, StyleResolver, TextBlock, TextInputOptions, TextSize, UiContext,
    };

    const QUALITY: &[SettingOption] = &[
        SettingOption::new("low", "Low"),
        SettingOption::new("medium", "Medium"),
        SettingOption::new("high", "High"),
    ];
    const MODES: &[SettingOption] = &[
        SettingOption::new("windowed", "Windowed"),
        SettingOption::new("borderless", "Borderless"),
        SettingOption::new("fullscreen", "Fullscreen"),
    ];
    const DISPLAY: &[Setting] = &[
        Setting::dropdown("mode", "Window mode", "borderless", MODES),
        Setting::toggle("vsync", "VSync", true).describe("Waits for the display; stops tearing"),
        Setting::number("fps", "Frame cap", 120.0, 30.0, 240.0, 10.0),
    ];
    const IMAGE: &[Setting] = &[
        Setting::slider("gamma", "Gamma", 2.2, 1.6, 2.8).decimals(1),
        Setting::choice("quality", "Texture quality", "medium", QUALITY),
    ];
    const VOLUME: &[Setting] = &[
        Setting::slider("master", "Master", 0.8, 0.0, 1.0).decimals(2),
        Setting::toggle("mute_unfocused", "Mute when unfocused", false),
    ];
    const SAVES: &[Setting] = &[Setting::toggle("cloud", "Cloud saves", true)
        .describe("Off: slots stay on this machine; the list is kept.")];
    const SAVE_FILES: &[Setting] = &[
        Setting::folder("save_dir", "Save folder", "~/saves"),
        Setting::file("import", "Import", "")
            .placeholder("/path/to/slot.sav")
            .accept(&["sav"]),
    ];
    /// The Saves page's own rows, drawn by [`Slots`].
    const SLOTS: u32 = 1;
    const MOVEMENT: &[Setting] = &[
        Setting::binding("jump", "Jump", Binding::Key(KeyCode::Space)),
        Setting::binding(
            "crouch",
            "Crouch",
            Binding::Char {
                c: 'c',
                ctrl: false,
                shift: false,
                alt: false,
            },
        ),
        Setting::action("reset", "Bindings", "Reset all"),
    ];
    const GAME: &[SettingsPage] = &[
        SettingsPage::new(
            "video",
            "Video",
            &[
                SettingsSection::new("Display", DISPLAY),
                SettingsSection::new("Image", IMAGE)
                    .describe("Applied from the next frame; no restart needed."),
            ],
        )
        .glyph("monitor"),
        SettingsPage::new("audio", "Audio", &[SettingsSection::new("Volume", VOLUME)])
            .glyph("speaker-high"),
        // A bare row and two paths, then the app's list: sections and
        // custom rows at once.
        SettingsPage::new(
            "saves",
            "Saves",
            &[
                SettingsSection::new("", SAVES),
                SettingsSection::new("Files", SAVE_FILES),
            ],
        )
        .custom_rows(SLOTS)
        .glyph("floppy-disk"),
    ];
    const INPUT: &[SettingsPage] = &[SettingsPage::new(
        "keys",
        "Keys",
        &[SettingsSection::new("Movement", MOVEMENT)],
    )
    .glyph("keyboard")];
    pub(super) const SCHEMA: SettingsSchema = SettingsSchema::new(&[
        SettingsTab::new("game", "Game", GAME),
        SettingsTab::new("input", "Input", INPUT),
    ]);

    /// Hooks that flag the Audio page, so a page's own badge shows; lock
    /// the (changed) VSync, so an unavailable row shows; and hide the frame
    /// cap.
    pub(super) struct Flagged;

    impl SettingsHooks for Flagged {
        fn page_badge(&self, page: &SettingsPage) -> Option<PageBadge> {
            (page.id == "audio").then(|| PageBadge::new("no device", PageBadgeTone::Danger))
        }

        fn unavailable(&self, setting: &Setting) -> Option<&str> {
            (setting.key == "vsync").then_some("Set by the benchmark preset")
        }

        fn hidden(&self, setting: &Setting) -> bool {
            setting.key == "fps"
        }
    }

    const NEW_SLOT: FocusId = 0x5107;
    const SLOT_NAMES: [&str; 2] = ["Chapter 4 · 12 h 40 min", "Chapter 1 · 38 min"];
    const SLOT_H: f32 = 28.0;

    /// The head of the Saves page's list.
    fn slots_head() -> SettingSection<'static> {
        SettingSection::new("Slots")
            .count(SLOT_NAMES.len())
            .action("New Slot", NEW_SLOT)
            .describe("Loaded top to bottom; the first that opens wins.")
    }

    /// Hooks that draw the Saves page's slots after its settings, and say
    /// whether a file system is there to browse.
    pub(super) struct Slots {
        pub(super) files: bool,
    }

    impl SettingsHooks for Slots {
        fn can_browse(&self, _setting: &Setting) -> bool {
            self.files
        }

        fn plan_custom(
            &mut self,
            _tag: u32,
            query: Option<&str>,
            layout: &CustomLayout,
            list: &mut DrawList,
        ) -> CustomPlan {
            if query.is_some() {
                return CustomPlan::default();
            }
            let width = layout.right - layout.left;
            let head = CustomRow {
                id: 0,
                height: slots_head().height(width, list, layout.styles),
                stops: vec![CustomStop::new(NEW_SLOT)],
            };
            let slots = (1..=SLOT_NAMES.len() as u64).map(|id| CustomRow {
                id,
                height: SLOT_H,
                stops: Vec::new(),
            });
            CustomPlan {
                rows: std::iter::once(head).chain(slots).collect(),
                count: 0,
            }
        }

        fn draw_custom(
            &mut self,
            _tag: u32,
            row: &PlacedRow,
            frame: &mut CustomFrame,
            ui: &mut UiContext,
        ) {
            let (left, right) = (frame.left, frame.right);
            match row.id {
                0 => {
                    slots_head().draw((left, right), row.top, frame.styles, ui);
                }
                id => {
                    let name = SLOT_NAMES[id as usize - 1];
                    let text = frame.styles.theme().text(name, left, row.top + 8.0);
                    let rule = frame.styles.color(StyleKey::RowRule);
                    let list = ui.list();
                    list.text(text);
                    list.quad(left, row.top + row.height - 1.0, right - left, 1.0, rule);
                }
            }
        }
    }

    /// The SettingList cases' own schema: a Network tab whose Servers and
    /// Rules pages the app draws.
    const SERVERS: u32 = 2;
    const RULES: u32 = 3;
    const NETWORK: &[SettingsPage] = &[
        SettingsPage::custom("servers", "Servers", SERVERS).glyph("hard-drives"),
        SettingsPage::custom("rules", "Rules", RULES).glyph("funnel"),
    ];
    pub(super) const LIST_SCHEMA: SettingsSchema =
        SettingsSchema::new(&[SettingsTab::new("network", "Network", NETWORK)]);

    const ADD_ITEM: FocusId = 0xADD;
    /// The focus id of an editor's field `i` is `FIELD + i`.
    const FIELD: FocusId = 0xF1E1D;
    /// The gap between a summary's name and its detail, as Forge's.
    const SUMMARY_GAP: f32 = 3.0;

    /// One item of a [`Listed`] page: its name, the mono line under it,
    /// and whether it is on (`None`: it can't be switched).
    pub(super) struct Entry {
        pub(super) key: u64,
        pub(super) name: &'static str,
        pub(super) detail: &'static str,
        pub(super) on: Option<bool>,
    }

    /// An editor's field: its label, value, hint and error.
    pub(super) struct Field {
        pub(super) label: &'static str,
        pub(super) value: &'static str,
        pub(super) hint: Option<&'static str>,
        pub(super) error: Option<&'static str>,
    }

    /// Hooks that draw a [`SettingList`] under a section head, the shape of
    /// cross-notifier's Servers and Rules pages.
    pub(super) struct Listed {
        pub(super) list: SettingList,
        pub(super) state: SettingListState,
        pub(super) head: SettingSection<'static>,
        pub(super) entries: Vec<Entry>,
        pub(super) editing: Option<u64>,
        pub(super) title: &'static str,
        pub(super) remove: &'static str,
        pub(super) fields: Vec<Field>,
        /// Where each summary was drawn last frame, by key.
        pub(super) summaries: Vec<(u64, Rect)>,
    }

    impl Listed {
        fn setting_field(field: &Field) -> SettingField<'_> {
            let mut out = SettingField::new(field.label);
            if let Some(hint) = field.hint {
                out = out.hint(hint);
            }
            if let Some(error) = field.error {
                out = out.error(error);
            }
            out
        }

        fn name(styles: &StyleResolver, text: &str, x: f32, y: f32) -> TextBlock {
            styles.theme().text(text, x, y)
        }

        fn detail(styles: &StyleResolver, text: &str, x: f32, y: f32) -> TextBlock {
            styles.mono_block(text, x, y, TextSize::Meta, Ink::Caption)
        }
    }

    impl SettingsHooks for Listed {
        fn plan_custom(
            &mut self,
            _tag: u32,
            _query: Option<&str>,
            layout: &CustomLayout,
            list: &mut DrawList,
        ) -> CustomPlan {
            let styles = layout.styles;
            let edges = (layout.left, layout.right);
            let width = edges.1 - edges.0;
            let head = CustomRow {
                id: 0,
                height: self.head.height(width, list, styles),
                stops: vec![CustomStop::new(ADD_ITEM)],
            };
            let summary_h = list.measure_block(&Self::name(styles, "A", 0.0, 0.0)).1
                + SUMMARY_GAP
                + list.measure_block(&Self::detail(styles, "A", 0.0, 0.0)).1;
            let control_h = styles.scalar(StyleKey::InputHeight);
            let field_w = SettingList::field_width(edges, styles);
            let items: Vec<SettingListItem> = self
                .entries
                .iter()
                .map(|entry| {
                    let mut item = SettingListItem::new(entry.key, summary_h);
                    if let Some(on) = entry.on {
                        item = item.on(on);
                    }
                    if self.editing != Some(entry.key) {
                        return item;
                    }
                    let editor = self.fields.iter().enumerate().fold(
                        SettingListEditor::new()
                            .title(self.title)
                            .remove_label(self.remove),
                        |editor, (i, field)| {
                            let height =
                                Self::setting_field(field).height(field_w, control_h, list, styles);
                            editor.field(height, vec![CustomStop::new(FIELD + i as FocusId)])
                        },
                    );
                    item.editing(editor)
                })
                .collect();
            let rows = self.list.plan(&items, &mut self.state, list, styles);
            CustomPlan {
                count: items.len(),
                rows: std::iter::once(head).chain(rows).collect(),
            }
        }

        fn draw_custom(
            &mut self,
            _tag: u32,
            row: &PlacedRow,
            frame: &mut CustomFrame,
            ui: &mut UiContext,
        ) {
            let styles = frame.styles;
            if row.id == 0 {
                self.head
                    .draw((frame.left, frame.right), row.top, styles, ui);
                return;
            }
            let (entries, fields, summaries) = (&self.entries, &self.fields, &mut self.summaries);
            let list = self.list;
            list.draw(row, &mut self.state, frame, ui, |part, ui| match part {
                SettingListPart::Summary { key, rect, .. } => {
                    summaries.retain(|(each, _)| *each != key);
                    summaries.push((key, rect));
                    let Some(entry) = entries.iter().find(|entry| entry.key == key) else {
                        return;
                    };
                    let list = ui.list();
                    let name = Self::name(styles, entry.name, rect.x, rect.y)
                        .with_max_width(rect.width)
                        .with_ellipsis();
                    let below = rect.y + list.measure_block(&name).1 + SUMMARY_GAP;
                    list.text(name);
                    list.text(
                        Self::detail(styles, entry.detail, rect.x, below)
                            .with_max_width(rect.width)
                            .with_ellipsis(),
                    );
                }
                SettingListPart::Field {
                    field, edges, top, ..
                } => {
                    let Some(spec) = fields.get(field) else {
                        return;
                    };
                    let setting = Self::setting_field(spec);
                    let control_h = styles.scalar(StyleKey::InputHeight);
                    let control = setting.draw(edges, top, control_h, ui.list(), styles);
                    ui.push();
                    ui.translate(control.x, control.y);
                    let mut text = spec.value.to_owned();
                    let options = TextInputOptions {
                        mono: true,
                        invalid: setting.invalid(),
                        ..TextInputOptions::default()
                    };
                    let _ = ui.text_input_with(
                        FIELD + field as FocusId,
                        &mut text,
                        "",
                        Some(control.width),
                        options,
                    );
                    ui.pop();
                }
            });
        }

        fn finish_custom(&mut self, _tag: u32, frame: &mut CustomFrame, ui: &mut UiContext) {
            let _ = self.list.finish(&mut self.state, frame, ui);
        }
    }
}

/// The settings view in its states, and the window that hosts it over a
/// screen.
///
/// Returns the states of the cases whose browse key is hovered, for their
/// tooltips to paint on a layer after the base pass, as a host's would.
#[must_use]
pub(super) fn settings_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    theme: &Theme,
) -> Vec<wgpu_gameui::SettingsState> {
    use gallery_settings::SCHEMA;
    use wgpu_gameui::{
        KeyboardNav, SettingSection, SettingsFrame, SettingsState, SettingsValues, SettingsView,
        SettingsWindow, SettingsWindowState, UiContext,
    };

    // Two settings off their defaults, so the dots, reset keys, live Restore
    // Defaults key and footer count show.
    let values = || {
        let mut values = SettingsValues::new(SCHEMA);
        values.set("vsync", false.into());
        values.set("quality", "high".into());
        values.set("save_dir", "~/Games/saves".into());
        values
    };
    let frame_input = |ui_state: &mut UiState, input: &mut InputState| {
        ui_state.set_screen(W as f32, 600.0);
        ui_state.begin_frame(input, theme, 0.0, &KeyboardNav);
    };

    flow.section(
        list,
        Category::Settings,
        "SettingsView",
        "tabs, page list and search over one schema",
    );
    // Forge's SettingsPanel, drawn from its SettingRows.
    flow.claim("settings/SettingsPanel");
    flow.claim("settings/SettingRow");
    type Setup = fn(&mut SettingsState);
    /// Which hooks a case draws with.
    #[derive(Clone, Copy, PartialEq)]
    enum Hooks {
        None,
        /// Flags a page, locks a row, hides another, and narrows the list.
        Flagged,
        /// Draws the Saves page's slots.
        Slots,
    }
    let cases: [(&str, Setup, Hooks); 5] = [
        ("Video page · two changed", |_| {}, Hooks::None),
        (
            "Search \"mute\" across tabs",
            |state| state.show_search("mute"),
            Hooks::None,
        ),
        (
            "Input tab",
            |state| {
                state.show_page(&SCHEMA, "keys");
            },
            Hooks::None,
        ),
        (
            "Flagged page, locked row, hidden cap · 150 list",
            |_| {},
            Hooks::Flagged,
        ),
        (
            "Saves: a row, two paths, then the app's slots",
            |state| {
                state.show_page(&SCHEMA, "saves");
            },
            Hooks::Slots,
        ),
    ];
    for (label, setup, which) in cases {
        let r = flow.cell(list, label, 560.0, 340.0);
        let mut values = values();
        let mut state = SettingsState::new();
        setup(&mut state);
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
        let mut flagged = gallery_settings::Flagged;
        let mut slots = gallery_settings::Slots { files: true };
        let view = SettingsView::new(SCHEMA);
        let mut view = match which {
            Hooks::None => view,
            Hooks::Flagged => view.hooks(&mut flagged).nav_width(150.0),
            Hooks::Slots => view.hooks(&mut slots),
        };
        let out = view.draw(r, &mut values, &mut state, frame);
        assert!(out.changed.is_empty(), "an idle view writes nothing");
        ui_state.end_frame(&[]);
    }

    // The Saves page with the pointer on the Save folder's browse key: a
    // first frame on a scratch list places the key, the second hovers it.
    // Without a file system the key is off but still says why.
    let mut tips = Vec::new();
    for (label, files) in [
        ("Saves · browse key hovered", true),
        ("Saves · no file system, key hovered", false),
    ] {
        let r = flow.cell(list, label, 560.0, 340.0);
        let mut values = values();
        let mut state = SettingsState::new();
        state.show_page(&SCHEMA, "saves");
        let mut slots = gallery_settings::Slots { files };
        let mut ui_state = UiState::new();
        let mut scratch = DrawList::new();
        let mut input = InputState::default();
        // A screen as tall as the page, so the tooltip isn't kept above
        // a cell far down the gallery.
        ui_state.set_screen(W as f32, 100_000.0);
        ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
        let frame = SettingsFrame::new(&mut scratch, &input, &mut ui_state, theme);
        SettingsView::new(SCHEMA)
            .hooks(&mut slots)
            .draw(r, &mut values, &mut state, frame);
        ui_state.end_frame(&[]);
        let key = state
            .browse_rect("save_dir")
            .expect("the Save folder's browse key");
        let mut input = InputState {
            mouse_x: key.x + key.width * 0.5,
            mouse_y: key.y + key.height * 0.5,
            ..InputState::default()
        };
        ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
        let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
        SettingsView::new(SCHEMA)
            .hooks(&mut slots)
            .draw(r, &mut values, &mut state, frame);
        ui_state.end_frame(&[]);
        tips.push(state);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingsWindow",
        "the view in a movable window over a scrim",
    );
    let r = flow.cell(list, "Open over a screen", 760.0, 580.0);
    dialog_stage(list, &StyleResolver::new(theme), r, "Game");
    let mut values = values();
    let mut state = SettingsWindowState::new();
    state.open();
    let mut ui_state = UiState::new();
    let mut input = InputState::default();
    frame_input(&mut ui_state, &mut input);
    let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
    let out = SettingsWindow::new(SCHEMA, "Settings").draw(r, &mut values, &mut state, frame);
    assert!(!out.close, "an idle window stays open");
    ui_state.end_frame(&[]);

    flow.section(
        list,
        Category::Settings,
        "SettingSection",
        "a section's head: title, count, key and sentence",
    );
    let styles = StyleResolver::new(theme);
    let heads = [
        ("Title", SettingSection::new("Display")),
        (
            "Count and key",
            SettingSection::new("Notification servers")
                .count(2)
                .action("Add Server", 1),
        ),
        (
            "Sentence",
            SettingSection::new("Calendar feeds from servers")
                .count(2)
                .describe("Pushed by the Work server. Change them in the server's config."),
        ),
        (
            "Long title",
            SettingSection::new("A title far longer than the strip has room for")
                .count(12)
                .action("Add Rule", 2),
        ),
    ];
    for (label, head) in heads {
        let width = 300.0;
        let height = head.height(width, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let mut ui = UiContext::interactive(list, &input, &mut ui_state, theme);
        head.draw(
            (r.x + 12.0, r.x + 12.0 + width),
            r.y + 4.0,
            &styles,
            &mut ui,
        );
        drop(ui);
        ui_state.end_frame(&[]);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingStatus",
        "a status line: dot, mono word in the tone's ink, wrapped detail",
    );
    use wgpu_gameui::{SettingStatus, SettingStatusTone};
    let lines = [
        (
            "Ok",
            SettingStatus::new(SettingStatusTone::Ok).label("connected"),
        ),
        (
            "Waiting",
            SettingStatus::new(SettingStatusTone::Waiting)
                .label("connecting")
                .detail("Second try in 4 s."),
        ),
        (
            "Running",
            SettingStatus::new(SettingStatusTone::Running)
                .label("testing")
                .detail("wss://notify.example.com/ws"),
        ),
        (
            "Error, wrapping",
            SettingStatus::new(SettingStatusTone::Error)
                .label("down")
                .detail("Connection refused by notify.example.com:9876. Retrying every 30 s."),
        ),
        (
            "Off",
            SettingStatus::new(SettingStatusTone::Off)
                .label("not saved")
                .detail("Connects when you press Done."),
        ),
        (
            "Idle, no word",
            SettingStatus::new(SettingStatusTone::Idle).detail("Not checked yet."),
        ),
    ];
    for (label, status) in lines {
        let width = 260.0;
        let height = status.height(width, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        status.draw((r.x + 12.0, r.x + 12.0 + width), r.y + 4.0, list, &styles);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingField",
        "an editor's field: carved label, the control, a hint or the errors under it",
    );
    use wgpu_gameui::{SettingField, StyleKey, TextInputOptions};
    let fields = [
        (
            "Hint",
            SettingField::new("Address").hint("ws:// or wss://, with the port."),
            "wss://notify.example.com/ws",
        ),
        (
            "Errors replace the hint",
            SettingField::new("Address")
                .hint("ws:// or wss://, with the port.")
                .error("Needs ws:// or wss:// in front.")
                .error("The port has to be 1 to 65535."),
            "notify.example.com:99999",
        ),
        (
            "Long label",
            SettingField::new("Shared secret for the server"),
            "",
        ),
    ];
    let control_h = styles.scalar(StyleKey::InputHeight);
    for (index, (label, field, text)) in fields.into_iter().enumerate() {
        let width = 340.0;
        let height = field.height(width, control_h, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        let control = field.draw(
            (r.x + 12.0, r.x + 12.0 + width),
            r.y + 4.0,
            control_h,
            list,
            &styles,
        );
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let mut ui = UiContext::interactive(list, &input, &mut ui_state, theme);
        ui.push();
        ui.translate(control.x, control.y);
        let mut text = text.to_owned();
        let options = TextInputOptions {
            mono: true,
            invalid: field.invalid(),
            ..TextInputOptions::default()
        };
        let _ = ui.text_input_with(
            900 + index as u64,
            &mut text,
            "secret",
            Some(control.width),
            options,
        );
        ui.pop();
        drop(ui);
        ui_state.end_frame(&[]);
    }

    setting_list_section(flow, list, theme);
    tips
}

/// The SettingList section: the Servers and Rules shapes on their custom
/// pages, an editor showing an error, and a drag on its way.
pub(super) fn setting_list_section(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    use gallery_settings::{Entry, Field, LIST_SCHEMA, Listed};
    use wgpu_gameui::{
        KeyboardNav, SettingList, SettingListState, SettingSection, SettingsFrame, SettingsState,
        SettingsValues, SettingsView,
    };

    flow.section(
        list,
        Category::Settings,
        "SettingList",
        "an ordered list edited in place: rows, an open editor, a drag",
    );
    let servers = |editing: Option<u64>, error: bool| Listed {
        list: SettingList::new(0x5E_0000)
            .numbered(false)
            .reorderable(false),
        state: SettingListState::new(),
        head: SettingSection::new("Notification servers")
            .count(2)
            .action("Add Server", 0xADD),
        entries: vec![
            Entry {
                key: 1,
                name: "Work",
                detail: "wss://notify.example.com/ws",
                on: Some(true),
            },
            Entry {
                key: 2,
                name: "Home lab",
                detail: "ws://10.0.0.12:9876/ws",
                on: Some(false),
            },
        ],
        editing,
        title: "server",
        remove: "Remove",
        fields: vec![
            Field {
                label: "Name",
                value: "Work",
                hint: None,
                error: None,
            },
            Field {
                label: "Address",
                value: if error {
                    "notify.example.com:99999"
                } else {
                    "wss://notify.example.com/ws"
                },
                hint: Some("ws:// or wss://, with the port."),
                error: error.then_some("Needs ws:// or wss:// in front."),
            },
        ],
        summaries: Vec::new(),
    };
    let rules = |editing: Option<u64>| Listed {
        list: SettingList::new(0x5F_0000),
        state: SettingListState::new(),
        head: SettingSection::new("Rules")
            .count(4)
            .action("Add Rule", 0xADD)
            .describe("Checked top to bottom; the first that matches wins."),
        entries: vec![
            Entry {
                key: 1,
                name: "Deploys",
                detail: "source = ci · sound: chime",
                on: Some(true),
            },
            Entry {
                key: 2,
                name: "Pager",
                detail: "title ~ /^PAGE/ · keep on screen",
                on: Some(true),
            },
            Entry {
                key: 3,
                name: "Newsletters",
                detail: "source = mail · suppress",
                on: Some(false),
            },
            Entry {
                key: 4,
                name: "Everything else",
                detail: "* · default",
                on: Some(true),
            },
        ],
        editing,
        title: "rule",
        remove: "Remove rule",
        fields: vec![
            Field {
                label: "Name",
                value: "Pager",
                hint: None,
                error: None,
            },
            Field {
                label: "Title",
                value: "^PAGE",
                hint: Some("A regular expression."),
                error: None,
            },
        ],
        summaries: Vec::new(),
    };
    // Each case: its label, the page, the hooks, and where a drag goes
    // (from an item's summary to a point in another's).
    type Drag = Option<(u64, u64)>;
    let cases: [(&str, &str, Listed, Drag); 5] = [
        ("Servers · collapsed", "servers", servers(None, false), None),
        (
            "Servers · editing",
            "servers",
            servers(Some(1), false),
            None,
        ),
        (
            "Servers · an error",
            "servers",
            servers(Some(1), true),
            None,
        ),
        ("Rules · editing the second", "rules", rules(Some(2)), None),
        (
            "Rules · dragging the first",
            "rules",
            rules(None),
            Some((1, 3)),
        ),
    ];
    for (label, page, mut hooks, drag) in cases {
        let r = flow.cell(list, label, 560.0, 400.0);
        let mut values = SettingsValues::new(LIST_SCHEMA);
        let mut state = SettingsState::new();
        state.show_page(&LIST_SCHEMA, page);
        let mut ui_state = UiState::new();
        ui_state.set_screen(W as f32, 100_000.0);
        // The frames before the one shown go to a scratch list: one to
        // place the rows, then the drag's press and its moves.
        let mut inputs = vec![InputState::default()];
        if let Some((from, to)) = drag {
            let mut scratch = DrawList::new();
            let mut input = InputState::default();
            ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
            let frame = SettingsFrame::new(&mut scratch, &input, &mut ui_state, theme);
            SettingsView::new(LIST_SCHEMA).hooks(&mut hooks).draw(
                r,
                &mut values,
                &mut state,
                frame,
            );
            ui_state.end_frame(&[]);
            let at = |key: u64| {
                let rect = hooks
                    .summaries
                    .iter()
                    .find(|(each, _)| *each == key)
                    .map(|(_, rect)| *rect)
                    .expect("a summary");
                (rect.x + rect.width * 0.3, rect.y + rect.height * 0.5)
            };
            let (start, end) = (at(from), at(to));
            let pressed = InputState {
                mouse_x: start.0,
                mouse_y: start.1,
                mouse_down: true,
                mouse_clicked: true,
                ..InputState::default()
            };
            // Below the middle of the target: the slot after it.
            let held = InputState {
                mouse_x: end.0,
                mouse_y: end.1 + 6.0,
                mouse_down: true,
                ..InputState::default()
            };
            inputs = vec![pressed, held.clone(), held];
        }
        let last = inputs.len() - 1;
        for (i, mut input) in inputs.into_iter().enumerate() {
            let mut scratch = DrawList::new();
            let target = if i == last { &mut *list } else { &mut scratch };
            ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
            let frame = SettingsFrame::new(target, &input, &mut ui_state, theme);
            SettingsView::new(LIST_SCHEMA).hooks(&mut hooks).draw(
                r,
                &mut values,
                &mut state,
                frame,
            );
            ui_state.end_frame(&[]);
        }
    }
}
