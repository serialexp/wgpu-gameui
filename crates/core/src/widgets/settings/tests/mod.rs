//! Headless frames of the settings view: what a click, a key and a pad
//! press do to the values and to focus.

use super::*;

mod list;
use crate::layout::Rect;
use crate::widgets::binding::{Binding, KeyCode, PadButton};
use crate::{
    DrawList, FocusId, GamepadNav, InputState, Theme, UiContext, UiState, map_gamepad, map_keyboard,
};

const QUALITY: &[SettingOption] = &[
    SettingOption::new("low", "Low"),
    SettingOption::new("medium", "Medium"),
    SettingOption::new("high", "High"),
];
const MODES: &[SettingOption] = &[
    SettingOption::new("window", "Windowed"),
    SettingOption::new("fullscreen", "Fullscreen"),
];
static VIDEO: &[Setting] = &[
    Setting::toggle("video.vsync", "VSync", true)
        .describe("Wait for the display before showing a frame.")
        .keywords(&["tearing"]),
    Setting::slider("video.gamma", "Gamma", 1.0, 0.5, 2.0).decimals(2),
    Setting::choice("video.quality", "Quality", "medium", QUALITY),
    Setting::dropdown("video.mode", "Mode", "window", MODES),
    Setting::number("video.fps", "Frame cap", 60.0, 30.0, 240.0, 10.0),
];
static KEYS: &[Setting] = &[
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
        &[SettingsPage::new(
            "keys",
            "Keys",
            &[SettingsSection::new("", KEYS)],
        )],
    ),
]);

const RECT: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 760.0,
    height: 520.0,
};

/// A view, its values and its screen, driven one frame at a time.
struct Harness {
    schema: SettingsSchema<'static>,
    values: SettingsValues,
    state: SettingsState,
    ui: UiState,
    theme: Theme,
    /// The page list's width, when not the default.
    nav_width: Option<f32>,
    /// What the last frame drew.
    list: DrawList,
}

impl Harness {
    fn new(schema: SettingsSchema<'static>) -> Self {
        let mut ui = UiState::new();
        ui.set_screen(800.0, 600.0);
        Self {
            schema,
            values: SettingsValues::new(schema),
            state: SettingsState::new(),
            ui,
            theme: Theme::default(),
            nav_width: None,
            list: DrawList::new(),
        }
    }

    /// One frame with `input` and `pad`.
    fn frame_with(&mut self, input: InputState, pad: GamepadNav) -> SettingsOutput<'static> {
        self.frame_hooked(input, pad, &mut Plain)
    }

    /// One frame with `input` and `pad`, asking `hooks`.
    fn frame_hooked(
        &mut self,
        mut input: InputState,
        pad: GamepadNav,
        hooks: &mut dyn SettingsHooks,
    ) -> SettingsOutput<'static> {
        let nav = |input: &mut InputState| {
            map_keyboard(input);
            map_gamepad(input, &pad);
        };
        self.ui
            .begin_frame(&mut input, &self.theme, 1.0 / 60.0, &nav);
        let mut list = DrawList::new();
        let frame =
            SettingsFrame::new(&mut list, &input, &mut self.ui, &self.theme).with_pad(Some(pad));
        let mut view = SettingsView::new(self.schema).hooks(hooks);
        if let Some(width) = self.nav_width {
            view = view.nav_width(width);
        }
        let out = view.draw(RECT, &mut self.values, &mut self.state, frame);
        self.ui.end_frame(&[]);
        self.list = list;
        out
    }

    /// Hover `(x, y)` for a frame, then click it, asking `hooks`.
    fn click_hooked(&mut self, x: f32, y: f32, hooks: &mut dyn SettingsHooks) {
        let pad = GamepadNav::default();
        let at = InputState {
            mouse_x: x,
            mouse_y: y,
            ..InputState::default()
        };
        self.frame_hooked(at.clone(), pad, hooks);
        self.frame_hooked(
            InputState {
                mouse_down: true,
                mouse_clicked: true,
                ..at.clone()
            },
            pad,
            hooks,
        );
        self.frame_hooked(
            InputState {
                mouse_released: true,
                ..at
            },
            pad,
            hooks,
        );
    }

    fn frame(&mut self, input: InputState) -> SettingsOutput<'static> {
        self.frame_with(input, GamepadNav::default())
    }

    fn idle(&mut self) -> SettingsOutput<'static> {
        self.frame(InputState::default())
    }

    fn pad(&mut self, pad: GamepadNav) -> SettingsOutput<'static> {
        self.frame_with(InputState::default(), pad)
    }

    /// Hover `(x, y)` for a frame, then click it.
    fn click(&mut self, x: f32, y: f32) -> SettingsOutput<'static> {
        self.frame(InputState {
            mouse_x: x,
            mouse_y: y,
            ..InputState::default()
        });
        self.frame(InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_down: true,
            mouse_clicked: true,
            ..InputState::default()
        });
        self.frame(InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_released: true,
            ..InputState::default()
        })
    }

    /// Hover `(x, y)` for a frame, then click it: every frame's output.
    fn click_each(&mut self, x: f32, y: f32) -> [SettingsOutput<'static>; 3] {
        let at = InputState {
            mouse_x: x,
            mouse_y: y,
            ..InputState::default()
        };
        [
            self.frame(at.clone()),
            self.frame(InputState {
                mouse_down: true,
                mouse_clicked: true,
                ..at.clone()
            }),
            self.frame(InputState {
                mouse_released: true,
                ..at
            }),
        ]
    }

    fn focused(&self) -> Option<FocusId> {
        self.ui.focus.focused()
    }

    fn field(&self, key: &str) -> FocusId {
        self.state.field_id(&self.schema, key).expect("a setting")
    }

    fn focus(&mut self, key: &str) {
        let id = self.field(key);
        self.ui.focus.focus(id);
    }
}

fn centre(rect: Rect) -> (f32, f32) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn changed_of(outs: &[SettingsOutput<'static>]) -> Vec<&'static str> {
    outs.iter()
        .flat_map(|out| out.changed.iter().copied())
        .collect()
}

#[test]
fn clicking_a_toggle_sets_its_value() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let control = h.state.control_rect("video.vsync").expect("drawn");
    let out = h.click(control.right() - 6.0, control.y + control.height / 2.0);
    assert!(!h.values.flag("video.vsync"));
    let _ = out;
    assert!(h.values.is_changed("video.vsync"));
}

#[test]
fn a_click_on_what_covers_the_view_changes_nothing_in_it() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let control = h.state.control_rect("video.vsync").expect("drawn");
    let (x, y) = (control.right() - 6.0, control.y + control.height / 2.0);
    let at = InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    let press = InputState {
        mouse_down: true,
        mouse_clicked: true,
        ..at.clone()
    };
    let mut clicked = false;
    for mut input in [at, press] {
        h.ui.begin_frame(&mut input, &h.theme, 1.0 / 60.0, &map_keyboard);
        let mut list = DrawList::new();
        let frame = SettingsFrame::new(&mut list, &input, &mut h.ui, &h.theme);
        SettingsView::new(h.schema).draw(RECT, &mut h.values, &mut h.state, frame);
        let mut over = UiContext::interactive(&mut list, &input, &mut h.ui, &h.theme);
        clicked = over.sense(crate::WidgetId(77), control).clicked;
        drop(over);
        h.ui.end_frame(&[]);
    }
    assert!(clicked, "what covers it has the click");
    assert!(h.values.flag("video.vsync"), "the toggle kept its value");
}

#[test]
fn a_changed_setting_has_a_reset_key_that_puts_it_back() {
    let mut h = Harness::new(SCHEMA);
    h.values.set("video.vsync", SettingValue::Flag(false));
    h.idle();
    let reset = h.state.reset_rect("video.vsync").expect("a reset key");
    assert!(h.state.reset_rect("video.gamma").is_none());
    let (x, y) = centre(reset);
    let outs = [h.click(x, y)];
    assert!(h.values.flag("video.vsync"));
    let _ = outs;
    h.idle();
    assert!(h.state.reset_rect("video.vsync").is_none());
}

#[test]
fn restore_defaults_resets_the_page() {
    let mut h = Harness::new(SCHEMA);
    h.values.set("video.vsync", SettingValue::Flag(false));
    h.values.set("video.fps", SettingValue::Number(120.0));
    h.idle();
    let (x, y) = centre(h.state.restore_rect().expect("a restore key"));
    h.frame(InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    });
    let pressed = h.frame(InputState {
        mouse_x: x,
        mouse_y: y,
        mouse_down: true,
        mouse_clicked: true,
        ..InputState::default()
    });
    let released = h.frame(InputState {
        mouse_x: x,
        mouse_y: y,
        mouse_released: true,
        ..InputState::default()
    });
    assert_eq!(h.values.changed_count(), 0);
    let mut changed = changed_of(&[pressed, released]);
    changed.sort_unstable();
    assert_eq!(changed, ["video.fps", "video.vsync"]);
}

#[test]
fn a_search_shows_only_what_matched() {
    let mut h = Harness::new(SCHEMA);
    h.state.show_search("gamma");
    h.idle();
    assert!(h.state.control_rect("video.gamma").is_some());
    assert!(h.state.control_rect("video.vsync").is_none());
    assert!(h.state.nav_rect(0).is_some());
    assert!(h.state.nav_rect(1).is_none());
    // A keyword finds its setting too, across tabs.
    h.state.show_search("tearing");
    h.idle();
    assert!(h.state.control_rect("video.vsync").is_some());
    h.state.show_search("jump");
    h.idle();
    assert!(h.state.control_rect("input.jump").is_some());
    assert_eq!(h.state.tab(), 0);
}

#[test]
fn a_search_that_finds_nothing_draws_no_rows() {
    let mut h = Harness::new(SCHEMA);
    h.state.show_search("zzz");
    h.idle();
    assert!(h.state.control_rect("video.vsync").is_none());
    assert!(h.state.nav_rect(0).is_none());
}

#[test]
fn the_shoulders_switch_tabs_and_wrap() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    assert!(h.state.tabs_shown());
    let r1 = GamepadNav {
        right_shoulder: true,
        ..GamepadNav::default()
    };
    let l1 = GamepadNav {
        left_shoulder: true,
        ..GamepadNav::default()
    };
    h.pad(r1);
    assert_eq!(h.state.tab(), 1);
    h.pad(r1);
    assert_eq!(h.state.tab(), 0);
    h.pad(l1);
    assert_eq!(h.state.tab(), 1);
    // Ctrl+Tab does the same from the keyboard.
    h.frame(InputState {
        key_tab: true,
        control_down: true,
        ..InputState::default()
    });
    assert_eq!(h.state.tab(), 0);
}

#[test]
fn clicking_a_tab_chip_opens_its_tab() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    assert!(h.state.tab_rect(2).is_none());
    let (x, y) = centre(h.state.tab_rect(1).expect("the second chip"));
    h.click(x, y);
    assert_eq!(h.state.tab(), 1);
    assert!(h.state.control_rect("input.jump").is_some());
}

#[test]
fn clicking_the_search_field_focuses_it() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let (x, y) = centre(h.state.search_rect().expect("a search field"));
    h.click(x, y);
    assert_eq!(h.focused(), Some(h.state.search_id()));
}

#[test]
fn switching_tabs_ends_a_search() {
    let mut h = Harness::new(SCHEMA);
    h.state.show_search("gamma");
    h.idle();
    h.pad(GamepadNav {
        right_shoulder: true,
        ..GamepadNav::default()
    });
    assert_eq!(h.state.query(), "");
    assert_eq!(h.state.tab(), 1);
}

#[test]
fn a_gamepad_walks_the_list_the_page_and_back_out() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let down = GamepadNav {
        dpad_down: true,
        ..GamepadNav::default()
    };
    let right = GamepadNav {
        dpad_right: true,
        ..GamepadNav::default()
    };
    let a = GamepadNav {
        south: true,
        ..GamepadNav::default()
    };
    let b = GamepadNav {
        east: true,
        ..GamepadNav::default()
    };
    h.pad(down);
    assert_eq!(h.focused(), Some(h.state.nav_id(0)));
    h.pad(right);
    assert_eq!(h.focused(), Some(h.field("video.vsync")));
    h.pad(a);
    assert!(!h.values.flag("video.vsync"));
    // A changed setting's reset key sits to its right.
    h.pad(right);
    let reset = h.focused().expect("focus");
    assert_ne!(reset, h.field("video.vsync"));
    h.pad(a);
    assert!(h.values.flag("video.vsync"));
    assert_eq!(h.focused(), Some(h.field("video.vsync")));
    h.pad(down);
    assert_eq!(h.focused(), Some(h.field("video.gamma")));
    let out = h.pad(b);
    assert!(!out.close);
    assert_eq!(h.focused(), Some(h.state.nav_id(0)));
    let out = h.pad(b);
    assert!(out.close);
}

#[test]
fn a_choice_and_a_number_step_from_the_pad() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let left = GamepadNav {
        dpad_left: true,
        ..GamepadNav::default()
    };
    let right = GamepadNav {
        dpad_right: true,
        ..GamepadNav::default()
    };
    h.focus("video.quality");
    h.pad(right);
    assert_eq!(h.values.text("video.quality"), "high");
    h.pad(left);
    h.pad(left);
    assert_eq!(h.values.text("video.quality"), "low");
    // At its first option, left steps back to the page list.
    h.pad(left);
    assert_eq!(h.focused(), Some(h.state.nav_id(0)));

    h.focus("video.fps");
    h.pad(right);
    assert_eq!(h.values.number("video.fps"), 70.0);
    h.pad(left);
    h.pad(left);
    assert_eq!(h.values.number("video.fps"), 50.0);
}

#[test]
fn a_dropdown_pick_sets_its_setting() {
    let h = Harness::new(SCHEMA);
    let mut values = SettingsValues::new(SCHEMA);
    let view = SettingsView::new(SCHEMA);
    let id = h.field("video.mode");
    assert_eq!(
        view.picked(id, 1, &mut values, &h.state),
        Some("video.mode")
    );
    assert_eq!(values.text("video.mode"), "fullscreen");
    assert_eq!(view.picked(id, 1, &mut values, &h.state), None);
    assert_eq!(
        view.picked(h.field("video.vsync"), 0, &mut values, &h.state),
        None
    );
}

static FILES: &[Setting] = &[
    Setting::file("cal.file", "File", "")
        .placeholder("/path/to/calendar.ics")
        .accept(&["ics"]),
    Setting::folder("log.dir", "Logs", "~/logs"),
];
/// Two paths: a file with a placeholder, and a folder.
static PATHS: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
    "cal",
    "Calendar",
    &[SettingsPage::new(
        "source",
        "Source",
        &[SettingsSection::new("Source", FILES)],
    )],
)]);

#[test]
fn a_path_is_a_mono_field_with_a_browse_key_after_it() {
    let mut h = Harness::new(PATHS);
    h.idle();
    let control = h.state.control_rect("cal.file").expect("drawn");
    let key = h.state.browse_rect("cal.file").expect("a browse key");
    // The key ends the control and is as tall as the field.
    assert_eq!(key.right(), control.right());
    assert_eq!((key.y, key.height), (control.y, control.height));
    assert!(key.width > 14.0 && key.width < 32.0, "{key:?}");
    assert!(drawn_text(&h, "…").is_some(), "the key's glyph");
    // The field takes what is left, 4 px short of the key.
    let field_w = key.x - 4.0 - control.x;
    let wells: Vec<_> = h
        .list
        .chrome_instances()
        .map(|quad| quad.rect)
        .filter(|rect| rect[0] == control.x && rect[1] == control.y)
        .collect();
    assert!(
        wells.iter().any(|rect| rect[2] == field_w),
        "{field_w} {wells:?}"
    );
    // Its placeholder is in the mono face.
    let placeholder = drawn_text(&h, "/path/to/calendar.ics").expect("the placeholder");
    assert_eq!(placeholder.font, h.theme.mono_font);
    assert!(h.state.browse_rect("log.dir").is_some());
}

#[test]
fn a_choice_widens_leftwards_until_its_labels_fit() {
    const PANELS: &[SettingOption] = &[
        SettingOption::new("auto", "Auto"),
        SettingOption::new("light", "Light panel"),
        SettingOption::new("dark", "Dark panel"),
    ];
    static TRAY: &[Setting] = &[
        Setting::choice("tray.icon", "Tray icon", "auto", PANELS)
            .describe("Auto reads the desktop colour scheme; pick a variant if it guesses wrong."),
        Setting::toggle("tray.dot", "Unread dot", true),
    ];
    static SCHEMA: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
        "all",
        "All",
        &[SettingsPage::new(
            "tray",
            "Tray",
            &[SettingsSection::new("", TRAY)],
        )],
    )]);
    let mut h = Harness::new(SCHEMA);
    h.idle();
    let choice = h.state.control_rect("tray.icon").expect("drawn");
    let toggle = h.state.control_rect("tray.dot").expect("drawn");
    assert!(choice.width > toggle.width, "{choice:?} {toggle:?}");
    assert_eq!(choice.right(), toggle.right(), "it keeps its right edge");
    assert!(choice.x < toggle.x, "and grows to the left");

    let styles = crate::StyleResolver::new(&h.theme);
    for label in ["Auto", "Light panel", "Dark panel"] {
        let need = styles.sans_width(&mut h.list, label, crate::style::TextSize::Menu);
        let text = drawn_text(&h, label).expect(label);
        assert!(
            text.max_width >= need,
            "{label} clipped: {}",
            text.max_width
        );
    }
    // The description wraps short of the wider control.
    let note = (h.list.texts.iter())
        .find(|t| t.content.as_str().starts_with("Auto reads"))
        .expect("the description");
    assert!(
        note.x + note.max_width < choice.x,
        "{} + {} {choice:?}",
        note.x,
        note.max_width
    );
}

#[test]
fn the_browse_key_asks_the_app_for_a_path() {
    let mut h = Harness::new(PATHS);
    h.idle();
    let (x, y) = centre(h.state.browse_rect("cal.file").expect("a browse key"));
    let outs = h.click_each(x, y);
    let asked: Vec<&str> = outs.iter().filter_map(|out| out.browse).collect();
    assert_eq!(asked, ["cal.file"]);
    // The app sets the path it picks; the view writes nothing.
    assert!(!h.values.is_changed("cal.file"));
    assert!(changed_of(&outs).is_empty());
}

#[test]
fn a_gamepad_steps_from_a_path_onto_its_browse_key_then_its_reset_key() {
    let mut h = Harness::new(PATHS);
    h.values
        .set("cal.file", SettingValue::Text("/tmp/work.ics".into()));
    h.idle();
    let side = |right: bool| GamepadNav {
        dpad_right: right,
        dpad_left: !right,
        ..GamepadNav::default()
    };
    let a = GamepadNav {
        south: true,
        ..GamepadNav::default()
    };
    h.focus("cal.file");
    h.pad(side(true));
    let browse = h.focused().expect("focus");
    assert_ne!(browse, h.field("cal.file"));
    assert_eq!(h.pad(a).browse, Some("cal.file"));
    // Right again: the reset key.
    h.pad(side(true));
    let reset = h.focused().expect("focus");
    assert_ne!(reset, browse);
    // And back: the browse key, then the field.
    h.pad(side(false));
    assert_eq!(h.focused(), Some(browse));
    h.pad(side(false));
    assert_eq!(h.focused(), Some(h.field("cal.file")));
    // Without a change there is no reset key: right stops at browse.
    h.values.reset("cal.file");
    h.idle();
    h.pad(side(true));
    h.pad(side(true));
    assert_eq!(h.focused(), Some(browse));
}

/// The tooltip the view leaves for the host this frame: its box and its
/// words.
fn tip(h: &Harness) -> Option<(Rect, Vec<String>)> {
    let mut layers = crate::LayerStack::new();
    h.state
        .draw_tooltip_layer(&mut layers, &crate::StyleResolver::new(&h.theme));
    let layer = layers
        .layers()
        .iter()
        .find(|layer| layer.kind == crate::layer::LayerKind::Tooltip)?;
    let words = layer.list.texts.iter().map(|text| text.content.to_string());
    Some((layer.rect, words.collect()))
}

fn hover(h: &mut Harness, rect: Rect) {
    let (x, y) = centre(rect);
    h.frame(InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    });
}

#[test]
fn hovering_a_browse_key_says_what_it_picks() {
    let mut h = Harness::new(PATHS);
    h.idle();
    assert!(tip(&h).is_none(), "nothing hovered, no tooltip");
    let key = h.state.browse_rect("cal.file").expect("a browse key");
    hover(&mut h, key);
    let (rect, words) = tip(&h).expect("hovering the key shows its tooltip");
    assert_eq!(words, ["Choose file\u{2026}"]);
    // Above the key, as Forge's tooltip sits.
    assert!(rect.bottom() <= key.y, "{rect:?} {key:?}");
    let key = h.state.browse_rect("log.dir").expect("a browse key");
    hover(&mut h, key);
    assert_eq!(tip(&h).expect("a tooltip").1, ["Choose folder\u{2026}"]);
    // Off the key: gone the same frame.
    let field = h.state.control_rect("cal.file").expect("drawn");
    hover(&mut h, field);
    assert!(tip(&h).is_none());
}

#[test]
fn a_browse_key_with_the_focus_shows_its_tooltip_too() {
    let mut h = Harness::new(PATHS);
    h.idle();
    let right = GamepadNav {
        dpad_right: true,
        ..GamepadNav::default()
    };
    let left = GamepadNav {
        dpad_left: true,
        ..GamepadNav::default()
    };
    h.focus("cal.file");
    h.pad(GamepadNav::default());
    assert!(tip(&h).is_none(), "the field has no tooltip");
    h.pad(right);
    assert_eq!(tip(&h).expect("a tooltip").1, ["Choose file\u{2026}"]);
    h.pad(left);
    assert!(tip(&h).is_none());
}

/// Hooks for an app that cannot browse.
struct NoFiles;

impl SettingsHooks for NoFiles {
    fn can_browse(&self, setting: &Setting) -> bool {
        let _ = setting;
        false
    }
}

#[test]
fn a_browse_key_the_app_cannot_answer_is_off_and_says_why() {
    let mut h = Harness::new(PATHS);
    h.values
        .set("cal.file", SettingValue::Text("/tmp/work.ics".into()));
    let pad = GamepadNav::default();
    h.frame_hooked(InputState::default(), pad, &mut NoFiles);
    let key = h.state.browse_rect("cal.file").expect("still drawn");
    // A click asks for nothing.
    let (x, y) = centre(key);
    let mut asked = Vec::new();
    for input in [
        InputState::default(),
        InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..InputState::default()
        },
        InputState {
            mouse_released: true,
            ..InputState::default()
        },
    ] {
        let input = InputState {
            mouse_x: x,
            mouse_y: y,
            ..input
        };
        asked.extend(h.frame_hooked(input, pad, &mut NoFiles).browse);
    }
    assert!(asked.is_empty(), "{asked:?}");
    // Hovered, it says why.
    let at = InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    h.frame_hooked(at, pad, &mut NoFiles);
    assert_eq!(tip(&h).expect("a tooltip").1, ["No file system connected"]);
    // A gamepad steps past it, onto the reset key.
    h.focus("cal.file");
    let right = GamepadNav {
        dpad_right: true,
        ..GamepadNav::default()
    };
    h.frame_hooked(InputState::default(), right, &mut NoFiles);
    let focused = h.focused().expect("focus");
    assert_ne!(focused, h.field("cal.file"));
    h.frame_hooked(
        InputState::default(),
        GamepadNav {
            south: true,
            ..GamepadNav::default()
        },
        &mut NoFiles,
    );
    assert!(!h.values.is_changed("cal.file"), "A pressed the reset key");
}

/// Open the Keys page, focus Jump and press it, so it waits for a key.
fn arm_jump(h: &mut Harness) {
    assert!(h.state.show_page(&SCHEMA, "keys"));
    h.idle();
    h.focus("input.jump");
    let out = h.frame(InputState {
        enter_pressed: true,
        ..InputState::default()
    });
    assert_eq!(out.listening, Some("input.jump"));
}

#[test]
fn a_binding_takes_the_next_key() {
    let mut h = Harness::new(SCHEMA);
    arm_jump(&mut h);
    let out = h.frame(InputState {
        text_input: "k".into(),
        ..InputState::default()
    });
    assert_eq!(out.changed, ["input.jump"]);
    assert_eq!(out.listening, None);
    assert_eq!(
        h.values.binding("input.jump"),
        Some(Binding::Char {
            c: 'k',
            ctrl: false,
            shift: false,
            alt: false
        })
    );
}

#[test]
fn escape_cancels_a_binding_without_closing() {
    let mut h = Harness::new(SCHEMA);
    arm_jump(&mut h);
    let out = h.frame(InputState {
        key_escape: true,
        ..InputState::default()
    });
    assert!(!out.close);
    assert_eq!(out.listening, None);
    assert!(!h.values.is_changed("input.jump"));
    assert_eq!(h.focused(), Some(h.field("input.jump")));
}

#[test]
fn a_binding_takes_a_pad_button_even_b() {
    let mut h = Harness::new(SCHEMA);
    arm_jump(&mut h);
    let out = h.pad(GamepadNav {
        east: true,
        ..GamepadNav::default()
    });
    assert!(!out.close);
    assert_eq!(
        h.values.binding("input.jump"),
        Some(Binding::Pad(PadButton::East))
    );
    assert_eq!(h.state.tab(), 1);
}

#[test]
fn an_action_reports_its_key() {
    let mut h = Harness::new(SCHEMA);
    assert!(h.state.show_page(&SCHEMA, "keys"));
    h.idle();
    h.focus("input.reset");
    let out = h.frame(InputState {
        enter_pressed: true,
        ..InputState::default()
    });
    assert_eq!(out.activated, Some("input.reset"));
}

#[test]
fn one_tab_draws_no_strip_and_one_page_no_list() {
    static ONE_PAGE: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
        "all",
        "All",
        &[SettingsPage::new(
            "video",
            "Video",
            &[SettingsSection::new("", VIDEO)],
        )],
    )]);
    static TWO_PAGES: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
        "all",
        "All",
        &[
            SettingsPage::new("video", "Video", &[SettingsSection::new("", VIDEO)]),
            SettingsPage::new("keys", "Keys", &[SettingsSection::new("", KEYS)]),
        ],
    )]);
    let mut h = Harness::new(ONE_PAGE);
    h.idle();
    assert!(!h.state.tabs_shown());
    assert!(h.state.tab_rect(0).is_none());
    assert!(h.state.search_rect().is_none());
    assert!(h.state.nav_rect(0).is_none());
    assert!(h.state.control_rect("video.vsync").is_some());
    // With no page list, B asks to close straight from a setting.
    h.focus("video.vsync");
    let out = h.pad(GamepadNav {
        east: true,
        ..GamepadNav::default()
    });
    assert!(out.close);

    let mut h = Harness::new(TWO_PAGES);
    h.idle();
    assert!(!h.state.tabs_shown());
    assert!(h.state.nav_rect(1).is_some());
}

#[test]
fn walking_the_page_list_opens_each_page() {
    static TWO_PAGES: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
        "all",
        "All",
        &[
            SettingsPage::new("video", "Video", &[SettingsSection::new("", VIDEO)]),
            SettingsPage::new("keys", "Keys", &[SettingsSection::new("", KEYS)]),
        ],
    )]);
    let mut h = Harness::new(TWO_PAGES);
    h.idle();
    let down = GamepadNav {
        dpad_down: true,
        ..GamepadNav::default()
    };
    h.pad(down);
    h.pad(down);
    assert_eq!(h.state.page(0), 1);
    assert!(h.state.control_rect("input.jump").is_some());
    let _ = Rect::default();
}

#[test]
fn clicking_a_page_row_opens_it() {
    let mut h = Harness::new(SCHEMA);
    h.pad(GamepadNav {
        right_shoulder: true,
        ..GamepadNav::default()
    });
    h.idle();
    assert_eq!(h.state.tab(), 1);
    let (x, y) = centre(h.state.nav_rect(0).expect("a page row"));
    h.click(x, y);
    assert_eq!(h.state.page(1), 0);
}

const SCREEN: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 800.0,
    height: 600.0,
};

/// One frame of the window, drawn the way a host draws it: into its modal
/// layer, with that layer's input.
fn window_frame(
    h: &mut Harness,
    window: &mut SettingsWindowState,
    mut input: InputState,
    pad: GamepadNav,
) -> SettingsOutput<'static> {
    let nav = |input: &mut InputState| {
        map_keyboard(input);
        map_gamepad(input, &pad);
    };
    h.ui.begin_frame(&mut input, &h.theme, 1.0 / 60.0, &nav);
    let mut layers = crate::LayerStack::new();
    let out = match window.push_layer(&mut layers, SCREEN) {
        Some(layer) => {
            let input = layers.input_for_layer(layer, &input);
            let list = &mut layers.layers_mut()[layer].list;
            let frame = SettingsFrame::new(list, &input, &mut h.ui, &h.theme)
                .on_layer(layer)
                .with_pad(Some(pad));
            SettingsWindow::new(h.schema, "Settings").draw(SCREEN, &mut h.values, window, frame)
        }
        None => SettingsOutput::default(),
    };
    h.ui.end_frame(layers.layers());
    out
}

#[test]
fn a_closed_window_pushes_no_layer_and_draws_nothing() {
    let window = SettingsWindowState::new();
    let mut layers = crate::LayerStack::new();
    assert!(!window.is_open());
    assert_eq!(window.push_layer(&mut layers, SCREEN), None);
    assert!(layers.layers().is_empty());
}

#[test]
fn the_window_opens_centred_and_b_closes_it() {
    let mut h = Harness::new(SCHEMA);
    let mut window = SettingsWindowState::new();
    window.open();
    window_frame(
        &mut h,
        &mut window,
        InputState::default(),
        GamepadNav::default(),
    );
    let rect = window.window_rect().expect("placed");
    assert_eq!(rect.width, SETTINGS_WINDOW_SIZE[0]);
    assert_eq!(rect.x, (SCREEN.width - SETTINGS_WINDOW_SIZE[0]) / 2.0);
    assert!(window.view.control_rect("video.vsync").is_some());
    let out = window_frame(
        &mut h,
        &mut window,
        InputState::default(),
        GamepadNav {
            east: true,
            ..GamepadNav::default()
        },
    );
    assert!(out.close);
    assert!(!window.is_open());
}

#[test]
fn the_window_opens_on_a_page() {
    let mut h = Harness::new(SCHEMA);
    let mut window = SettingsWindowState::new();
    assert!(!window.show_page(&SCHEMA, "nope"));
    assert!(!window.is_open());
    assert!(window.show_page(&SCHEMA, "keys"));
    assert!(window.is_open());
    window_frame(
        &mut h,
        &mut window,
        InputState::default(),
        GamepadNav::default(),
    );
    assert!(window.view.control_rect("input.jump").is_some());
}

#[test]
fn escape_while_listening_cancels_without_closing_the_window() {
    let mut h = Harness::new(SCHEMA);
    let mut window = SettingsWindowState::new();
    assert!(window.show_page(&SCHEMA, "keys"));
    let idle = GamepadNav::default();
    window_frame(&mut h, &mut window, InputState::default(), idle);
    let jump = window
        .view
        .field_id(&SCHEMA, "input.jump")
        .expect("a setting");
    h.ui.focus.focus(jump);
    let out = window_frame(
        &mut h,
        &mut window,
        InputState {
            enter_pressed: true,
            ..InputState::default()
        },
        idle,
    );
    assert_eq!(out.listening, Some("input.jump"));
    let out = window_frame(
        &mut h,
        &mut window,
        InputState {
            key_escape: true,
            ..InputState::default()
        },
        idle,
    );
    assert!(!out.close);
    assert!(window.is_open());
    assert_eq!(out.listening, None);
    assert!(!h.values.is_changed("input.jump"));
}

/// The hooks of a test that needs none.
struct Plain;

impl SettingsHooks for Plain {}

const PROVIDERS: u32 = 1;
const SERVERS: u32 = 7;
static NETWORK: &[Setting] = &[
    Setting::toggle("net.sync", "Sync", true),
    Setting::dropdown_from("net.provider", "Provider", "local", PROVIDERS),
];
/// A schema leaning on its hooks: options from the app, and a page the app
/// draws.
static HOOKED: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
    "net",
    "Network",
    &[
        SettingsPage::new(
            "general",
            "General",
            &[SettingsSection::new("Sync", NETWORK)],
        ),
        SettingsPage::custom("servers", "Servers", SERVERS),
    ],
)]);

/// Hooks that answer for [`HOOKED`] and record what the view asked of them.
#[derive(Default)]
struct Recorder {
    /// Whether Sync is locked.
    locked: bool,
    /// The settings the app hides.
    hidden: Vec<&'static str>,
    /// How many servers differ from their default.
    changed: usize,
    /// The custom rows drawn, in order.
    drawn: Vec<u64>,
    /// The custom pages restored.
    restored: Vec<u32>,
    /// Where the section head a custom row drew put its Add key.
    add_key: Option<Rect>,
    /// How many times that key was pressed.
    added: usize,
}

const ADD_SERVER: FocusId = 0x5E4;

/// The Servers page's head, as the [`Recorder`] draws it.
fn servers_head() -> SettingSection<'static> {
    SettingSection::new("Servers")
        .count(2)
        .action("Add Server", ADD_SERVER)
}

impl SettingsHooks for Recorder {
    fn options(&self, tag: u32) -> Vec<SettingOption<'_>> {
        match tag {
            PROVIDERS => vec![
                SettingOption::new("local", "Local"),
                SettingOption::new("cloud", "Cloud"),
            ],
            _ => Vec::new(),
        }
    }

    fn unavailable(&self, setting: &Setting) -> Option<&str> {
        (self.locked && setting.key == "net.sync").then_some("Set by your administrator")
    }

    fn hidden(&self, setting: &Setting) -> bool {
        self.hidden.contains(&setting.key)
    }

    fn custom_changed(&self, tag: u32) -> usize {
        if tag == SERVERS { self.changed } else { 0 }
    }

    fn custom_restore(&self, tag: u32) -> Option<bool> {
        (tag == SERVERS).then_some(self.changed > 0)
    }

    fn restore_custom(&mut self, tag: u32) {
        self.restored.push(tag);
        self.changed = 0;
    }

    fn plan_custom(
        &mut self,
        _tag: u32,
        query: Option<&str>,
        layout: &CustomLayout,
        list: &mut DrawList,
    ) -> CustomPlan {
        let rows: Vec<CustomRow> = [(1, "alpha"), (2, "beta")]
            .into_iter()
            .filter(|(_, name)| query.is_none_or(|query| name.contains(query)))
            .map(|(id, _)| CustomRow {
                id,
                height: match id {
                    1 => servers_head().height(layout.right - layout.left, list, layout.styles),
                    _ => 30.0,
                },
                stops: Vec::new(),
            })
            .collect();
        CustomPlan {
            count: rows.len(),
            rows,
        }
    }

    fn draw_custom(
        &mut self,
        _tag: u32,
        row: &PlacedRow,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) {
        self.drawn.push(row.id);
        if row.id == 1 {
            let edges = (frame.left, frame.right);
            let head = servers_head();
            self.add_key = head.action_rect(edges, row.top, ui.list(), frame.styles);
            if head.draw(edges, row.top, frame.styles, ui) {
                self.added += 1;
            }
        }
    }
}

#[test]
fn an_unavailable_setting_ignores_a_click() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Recorder {
        locked: true,
        ..Recorder::default()
    };
    let pad = GamepadNav::default();
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    let control = h.state.control_rect("net.sync").expect("drawn");
    h.click_hooked(
        control.right() - 6.0,
        control.y + control.height / 2.0,
        &mut hooks,
    );
    assert!(!h.values.is_changed("net.sync"));
    // Unlocked, the same click sets it.
    hooks.locked = false;
    h.click_hooked(
        control.right() - 6.0,
        control.y + control.height / 2.0,
        &mut hooks,
    );
    assert!(h.values.is_changed("net.sync"));
}

#[test]
fn a_dropdown_from_picks_among_the_hooks_options() {
    let h = Harness::new(HOOKED);
    let mut hooks = Recorder::default();
    let mut values = SettingsValues::new(HOOKED);
    let id = h.field("net.provider");
    let view = SettingsView::new(HOOKED).hooks(&mut hooks);
    assert_eq!(
        view.picked(id, 1, &mut values, &h.state),
        Some("net.provider")
    );
    assert_eq!(values.text("net.provider"), "cloud");
    assert_eq!(view.picked(id, 2, &mut values, &h.state), None);
}

#[test]
fn a_custom_page_draws_its_rows_and_restores_through_the_hooks() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Recorder::default();
    let pad = GamepadNav::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    assert_eq!(hooks.drawn, [1, 2]);
    // A row heads its own section as the view heads its sections, and its
    // key reports a press.
    let (x, y) = centre(hooks.add_key.expect("an Add key"));
    h.click_hooked(x, y, &mut hooks);
    assert_eq!(hooks.added, 1);
    let restore = h.state.restore_rect().expect("a restore key");
    // Nothing changed yet: the key is there but does nothing.
    let (x, y) = centre(restore);
    h.click_hooked(x, y, &mut hooks);
    assert!(hooks.restored.is_empty());
    hooks.changed = 2;
    h.click_hooked(x, y, &mut hooks);
    assert_eq!(hooks.restored, [SERVERS]);
}

#[test]
fn a_search_reaches_into_custom_pages() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Recorder::default();
    h.state.show_search("beta");
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    assert_eq!(hooks.drawn, [2]);
    assert!(h.state.nav_rect(0).is_some());
    assert!(h.state.nav_rect(1).is_none());
}

static RULES: &[Setting] = &[Setting::toggle("rules.on", "Apply rules", true)];
/// A page with a bare row of settings and the app's rows after it, the shape
/// of cross-notifier's Rules page.
static MIXED: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
    "net",
    "Network",
    &[
        SettingsPage::new("rules", "Rules", &[SettingsSection::new("", RULES)])
            .custom_rows(SERVERS),
        SettingsPage::new(
            "general",
            "General",
            &[SettingsSection::new("Sync", NETWORK)],
        ),
    ],
)]);

#[test]
fn a_mixed_page_draws_its_settings_then_its_rows() {
    let mut h = Harness::new(MIXED);
    let mut hooks = Recorder::default();
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    assert_eq!(hooks.drawn, [1, 2]);
    let toggle = h.state.control_rect("rules.on").expect("drawn");
    let add = hooks.add_key.expect("an Add key");
    assert!(add.y > toggle.bottom(), "{toggle:?} {add:?}");
}

#[test]
fn a_mixed_pages_count_adds_its_settings_and_its_rows() {
    let mut h = Harness::new(MIXED);
    let mut hooks = Recorder {
        changed: 2,
        ..Recorder::default()
    };
    h.values.set("rules.on", SettingValue::Flag(false));
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    assert!(drawn_text(&h, "3").is_some(), "one setting and two rows");
}

#[test]
fn restoring_a_mixed_page_restores_what_changed_in_each_part() {
    let mut h = Harness::new(MIXED);
    let mut hooks = Recorder::default();
    let pad = GamepadNav::default();
    // Only the setting changed: the key works, and leaves the rows alone.
    h.values.set("rules.on", SettingValue::Flag(false));
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    let (x, y) = centre(h.state.restore_rect().expect("a restore key"));
    h.click_hooked(x, y, &mut hooks);
    assert!(!h.values.is_changed("rules.on"));
    assert!(hooks.restored.is_empty());
    // Only the rows changed: the key works too.
    hooks.changed = 1;
    h.click_hooked(x, y, &mut hooks);
    assert_eq!(hooks.restored, [SERVERS]);
    // Both changed: one press restores both.
    hooks.changed = 1;
    h.values.set("rules.on", SettingValue::Flag(false));
    h.click_hooked(x, y, &mut hooks);
    assert!(!h.values.is_changed("rules.on"));
    assert_eq!(hooks.restored, [SERVERS, SERVERS]);
}

#[test]
fn a_search_counts_a_mixed_pages_settings_and_rows() {
    let mut h = Harness::new(MIXED);
    let mut hooks = Recorder::default();
    // "Apply rules" and the row "alpha"; "beta" doesn't match.
    h.state.show_search("p");
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    // The Servers head draws a "2" of its own, in the caption ink.
    let ink = crate::color::text_color(Theme::default().accent_match);
    let count = |text: &str| {
        h.list
            .texts
            .iter()
            .any(|block| block.content == text && block.color == ink)
    };
    assert!(count("2"), "Rules' match count");
    assert!(h.state.control_rect("rules.on").is_some());
    assert_eq!(hooks.drawn, [1]);
}

/// A custom page taller than the view, revealing its last row, which has a
/// key with a tooltip.
struct Tall {
    /// Whether the last row was asked into view yet.
    revealed: bool,
    /// Each drawn row's top, in the page's scrolled space.
    tops: Vec<(u64, f32)>,
    /// Where the last row's key was drawn, in the page's scrolled space.
    key: Option<Rect>,
}

/// The key on [`Tall`]'s last row.
const KEY_LAST: FocusId = 0xA4;

impl SettingsHooks for Tall {
    fn plan_custom(
        &mut self,
        _tag: u32,
        _query: Option<&str>,
        _layout: &CustomLayout,
        _list: &mut DrawList,
    ) -> CustomPlan {
        let rows: Vec<CustomRow> = (1..=40)
            .map(|id| CustomRow {
                id,
                height: 40.0,
                stops: match id {
                    40 => vec![CustomStop::new(KEY_LAST)],
                    _ => Vec::new(),
                },
            })
            .collect();
        CustomPlan {
            count: rows.len(),
            rows,
        }
    }

    fn draw_custom(
        &mut self,
        _tag: u32,
        row: &PlacedRow,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) {
        if !self.revealed {
            self.revealed = true;
            frame.reveal(40);
        }
        self.tops.push((row.id, row.top));
        if row.id == 40 {
            ui.with_draw_context(|cx| cx.register_focus(KEY_LAST));
            let key = Rect::new(frame.left, row.top + 10.0, 20.0, 20.0);
            self.key = Some(key);
            frame.tooltip("Last", key, Some(KEY_LAST));
        }
    }
}

#[test]
fn the_page_scroll_maps_a_custom_row_onto_the_screen() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Tall {
        revealed: false,
        tops: Vec::new(),
        key: None,
    };
    let pad = GamepadNav::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    assert_eq!(h.state.page_scroll(), 0.0);
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    for _ in 0..60 {
        hooks.tops.clear();
        h.frame_hooked(InputState::default(), pad, &mut hooks);
    }
    let scroll = h.state.page_scroll();
    assert!(scroll > 0.0, "the reveal scrolled the page");
    let (_, top) = *hooks.tops.iter().find(|(id, _)| *id == 40).expect("drawn");
    let on_screen = top - scroll;
    assert!(
        on_screen > 0.0 && on_screen + 40.0 <= RECT.y + RECT.height,
        "{on_screen}"
    );
}

#[test]
fn the_app_can_ask_a_custom_row_into_view() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Tall {
        revealed: true,
        tops: Vec::new(),
        key: None,
    };
    let pad = GamepadNav::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    h.state.reveal(40);
    for _ in 0..60 {
        hooks.tops.clear();
        h.frame_hooked(InputState::default(), pad, &mut hooks);
    }
    let scroll = h.state.page_scroll();
    assert!(scroll > 0.0, "the reveal scrolled the page");
    let (_, top) = *hooks.tops.iter().find(|(id, _)| *id == 40).expect("drawn");
    let page = h.state.page_rect().expect("the page was drawn");
    assert!(
        top - scroll + 40.0 <= page.bottom(),
        "{top} {scroll} {page:?}"
    );
}

/// [`HOOKED`]'s first page with a sentence under its section.
static DESCRIBED: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
    "net",
    "Network",
    &[SettingsPage::new(
        "general",
        "General",
        &[SettingsSection::new("Sync", NETWORK).describe("Kept in step with the other devices.")],
    )],
)]);

#[test]
fn a_sections_description_pushes_its_rows_down() {
    let pad = GamepadNav::default();
    let mut plain = Harness::new(HOOKED);
    plain.frame_hooked(InputState::default(), pad, &mut Recorder::default());
    let mut described = Harness::new(DESCRIBED);
    described.frame_hooked(InputState::default(), pad, &mut Recorder::default());
    let at = |h: &Harness| h.state.control_rect("net.sync").expect("drawn").y;
    // The sentence and the space around it: 7 above, 4 below, one line.
    let theme = Theme::default();
    let styles = crate::StyleResolver::new(&theme);
    let mut list = DrawList::new();
    let head = SettingSection::new("Sync");
    let gap = head
        .describe("Kept in step with the other devices.")
        .height(500.0, &mut list, &styles)
        - head.height(500.0, &mut list, &styles);
    assert!(gap > 11.0, "{gap}");
    assert_eq!(at(&described) - at(&plain), gap);
}

/// Hooks giving the Servers page a badge.
struct Badged(Option<PageBadge>);

impl SettingsHooks for Badged {
    fn page_badge(&self, page: &SettingsPage) -> Option<PageBadge> {
        (page.id == "servers").then(|| self.0.clone()).flatten()
    }

    fn custom_changed(&self, tag: u32) -> usize {
        if tag == SERVERS { 3 } else { 0 }
    }
}

/// The text the last frame drew as `content`, if any.
fn drawn_text<'l>(h: &'l Harness, content: &str) -> Option<&'l crate::TextBlock> {
    h.list.texts.iter().find(|block| block.content == content)
}

#[test]
fn a_page_row_shows_its_changed_count_unless_the_app_badges_it() {
    let theme = Theme::default();
    let ink = |color| crate::color::text_color(color);
    let pad = GamepadNav::default();
    let mut h = Harness::new(HOOKED);
    h.values.set("net.sync", SettingValue::Flag(false));
    h.frame_hooked(InputState::default(), pad, &mut Badged(None));
    // General has one change, Servers three; both in the dirty ink.
    let general = drawn_text(&h, "1").expect("General's count");
    assert_eq!(general.color, ink(theme.accent_dirty));
    assert!(drawn_text(&h, "3").is_some(), "Servers' count");

    let down = PageBadge::new("2 down", PageBadgeTone::Danger);
    h.frame_hooked(InputState::default(), pad, &mut Badged(Some(down)));
    let badge = drawn_text(&h, "2 down").expect("the app's badge");
    assert_eq!(badge.color, ink(theme.danger_hint));
    assert!(
        drawn_text(&h, "3").is_none(),
        "the badge replaces the count"
    );

    // An empty badge is none: the count comes back.
    let empty = PageBadge::new("", PageBadgeTone::Danger);
    h.frame_hooked(InputState::default(), pad, &mut Badged(Some(empty)));
    assert!(drawn_text(&h, "3").is_some());
}

#[test]
fn a_search_counts_its_matches_in_the_match_ink_over_any_badge() {
    let theme = Theme::default();
    let mut h = Harness::new(HOOKED);
    h.state.show_search("sync");
    let down = PageBadge::new("2 down", PageBadgeTone::Danger);
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Badged(Some(down)),
    );
    let count = drawn_text(&h, "1").expect("General's match count");
    assert_eq!(count.color, crate::color::text_color(theme.accent_match));
    assert!(drawn_text(&h, "2 down").is_none());
}

#[test]
fn the_page_list_takes_the_width_it_is_given() {
    let mut h = Harness::new(HOOKED);
    h.idle();
    assert_eq!(h.state.page_rect().expect("a page").x, RECT.x + 158.0);
    h.nav_width = Some(150.0);
    h.idle();
    assert_eq!(h.state.page_rect().expect("a page").x, RECT.x + 150.0);
    assert_eq!(h.state.nav_rect(0).expect("a row").width, 150.0 - 12.0);
}

#[test]
fn the_page_lists_column_has_a_carved_right_edge() {
    let theme = Theme::default();
    let mut h = Harness::new(HOOKED);
    h.idle();
    let column = h.state.nav_rect(0).expect("a row");
    let right = column.right() + 6.0;
    let quads: Vec<_> = h
        .list
        .chrome_instances()
        .map(|quad| (quad.rect, quad.bg))
        .collect();
    let at = |x: f32, color: [f32; 4]| {
        quads
            .iter()
            .any(|(rect, bg)| rect[0] == x && rect[2] == 1.0 && *bg == color)
    };
    assert!(at(right - 1.0, theme.panel_border), "{quads:?}");
    assert!(at(right, theme.panel_highlight), "{quads:?}");
}

// ---------------------------------------------------------------------------
// Setting rows (Forge `SettingRow`)
// ---------------------------------------------------------------------------

/// The left edge of a page's labels, with the default page list.
fn labels_left() -> f32 {
    RECT.x + 158.0 + 22.0
}

#[test]
fn a_changed_settings_dot_is_the_dirty_accent_and_glows() {
    let theme = Theme::default();
    let mut h = Harness::new(HOOKED);
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let dots = |h: &Harness| {
        h.list
            .chrome_instances()
            .filter(|quad| quad.bg == theme.accent_dirty && quad.rect[2] == 5.0)
            .map(|quad| quad.rect)
            .collect::<Vec<_>>()
    };
    assert!(dots(&h).is_empty(), "nothing changed, no dot");

    h.values.set("net.sync", SettingValue::Flag(false));
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let dot = *dots(&h).first().expect("a dot");
    // 5 px, 11 px left of the label, so 6 px clear of it.
    assert_eq!((dot[0], dot[3]), (labels_left() - 11.0, 5.0));
    assert!(
        h.list
            .shadow_instances()
            .any(|glow| glow.color == theme.accent_glow && glow.element_rect == dot),
        "the dot glows"
    );
}

#[test]
fn a_rows_label_is_carved_and_sits_three_below_its_control() {
    let mut h = Harness::new(HOOKED);
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let control = h.state.control_rect("net.sync").expect("drawn");
    let label = drawn_text(&h, "Sync").expect("the label");
    assert_eq!(label.y, control.y + 3.0);
    assert_eq!(label.x, labels_left());
    let carve = label.shadow.as_ref().expect("a carve");
    assert_eq!((carve.color.a(), carve.offset), (128, [0.0, -1.0]));
}

#[test]
fn a_changed_settings_reset_key_is_17_and_two_down() {
    let mut h = Harness::new(HOOKED);
    h.values.set("net.sync", SettingValue::Flag(false));
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let control = h.state.control_rect("net.sync").expect("drawn");
    let reset = h.state.reset_rect("net.sync").expect("a reset key");
    assert_eq!((reset.width, reset.height), (17.0, 17.0));
    assert_eq!(reset.y, control.y + 2.0);
}

#[test]
fn an_unavailable_row_is_dimmed_whole_in_its_own_inks() {
    let theme = Theme::default();
    let styles = crate::StyleResolver::new(&theme);
    let mut h = Harness::new(HOOKED);
    h.values.set("net.sync", SettingValue::Flag(false));
    let mut hooks = Recorder {
        locked: true,
        ..Recorder::default()
    };
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    // The label keeps the changed ink, at 0.45 of its alpha.
    let emph = crate::color::text_color(styles.ink(crate::style::Ink::Emph));
    let label = drawn_text(&h, "Sync").expect("the label");
    assert_eq!(
        (label.color.r(), label.color.g(), label.color.b()),
        (emph.r(), emph.g(), emph.b())
    );
    let dimmed = f32::from(emph.a()) * 0.45;
    assert!(
        (f32::from(label.color.a()) - dimmed).abs() <= 1.0,
        "{} vs {dimmed}",
        label.color.a()
    );
    // The reason still shows, and so do the dot and the reset key, dimmed.
    assert!(drawn_text(&h, "Set by your administrator").is_some());
    let mut dot = theme.accent_dirty;
    dot[3] *= 0.45;
    assert!(
        h.list.chrome_instances().any(|quad| quad.bg == dot),
        "a dimmed dot"
    );
    assert!(h.state.reset_rect("net.sync").is_some(), "a reset key");
    // Nothing on the row is greyed a second time: the rule under it is the
    // row rule at 0.45.
    let mut rule = theme.row_rule;
    rule[3] *= 0.45;
    assert!(
        h.list
            .chrome_instances()
            .any(|quad| quad.bg == rule && quad.rect[3] == 1.0),
        "a dimmed rule"
    );
}

#[test]
fn an_unavailable_rows_reset_key_ignores_a_click() {
    let mut h = Harness::new(HOOKED);
    h.values.set("net.sync", SettingValue::Flag(false));
    let mut hooks = Recorder {
        locked: true,
        ..Recorder::default()
    };
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    let (x, y) = centre(h.state.reset_rect("net.sync").expect("a reset key"));
    h.click_hooked(x, y, &mut hooks);
    assert!(h.values.is_changed("net.sync"));
}

#[test]
fn a_search_lights_the_match_in_a_label() {
    let theme = Theme::default();
    let mut h = Harness::new(HOOKED);
    h.state.show_search("YN");
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let label = drawn_text(&h, "Sync").expect("the label");
    let lit: Vec<_> = label
        .style_ranges
        .iter()
        .map(|range| (range.range.clone(), range.color))
        .collect();
    assert_eq!(lit, vec![(1..3, Some(theme.accent_match))]);
    // Off a search, nothing is lit.
    h.state.show_search("");
    h.frame_hooked(
        InputState::default(),
        GamepadNav::default(),
        &mut Recorder::default(),
    );
    let label = drawn_text(&h, "Sync").expect("the label");
    assert!(label.style_ranges.is_empty());
}

#[test]
fn a_hidden_setting_leaves_its_page_the_search_and_the_counts() {
    let mut h = Harness::new(HOOKED);
    h.values
        .set("net.provider", SettingValue::Text("cloud".to_owned()));
    let mut hooks = Recorder {
        hidden: vec!["net.provider"],
        ..Recorder::default()
    };
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    assert!(h.state.control_rect("net.provider").is_none(), "not drawn");
    assert!(h.state.control_rect("net.sync").is_some());
    // Its change counts nowhere: no page count, no Restore Defaults to press,
    // and the footer says all defaults.
    assert!(drawn_text(&h, "1").is_none(), "no page count");
    assert!(drawn_text(&h, "all defaults").is_some());

    // A search does not find it.
    h.state.show_search("provider");
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    assert!(h.state.control_rect("net.provider").is_none());
    assert!(h.state.nav_rect(0).is_none(), "no page matched");

    // Restore Defaults leaves it alone.
    h.state.show_search("");
    h.values.set("net.sync", SettingValue::Flag(false));
    h.frame_hooked(InputState::default(), GamepadNav::default(), &mut hooks);
    let (x, y) = centre(h.state.restore_rect().expect("a restore key"));
    h.click_hooked(x, y, &mut hooks);
    assert!(!h.values.is_changed("net.sync"));
    assert!(h.values.is_changed("net.provider"), "hidden, so kept");
}

const KEY_A: FocusId = 0xA1;
const KEY_B: FocusId = 0xA2;
const KEY_C: FocusId = 0xA3;

/// Custom rows with keys in a line, the shape of a list's row (a switch and
/// an edit key) over a row with one key that shows a tooltip.
#[derive(Default)]
struct Line {
    /// Where the last frame drew the second row's key, in the page's space.
    key: Option<Rect>,
}

impl SettingsHooks for Line {
    fn plan_custom(
        &mut self,
        _tag: u32,
        _query: Option<&str>,
        _layout: &CustomLayout,
        _list: &mut DrawList,
    ) -> CustomPlan {
        let rows = vec![
            CustomRow {
                id: 1,
                height: 30.0,
                stops: vec![CustomStop::new(KEY_A), CustomStop::text(KEY_B)],
            },
            CustomRow {
                id: 2,
                height: 30.0,
                stops: vec![CustomStop::new(KEY_C)],
            },
        ];
        CustomPlan {
            count: rows.len(),
            rows,
        }
    }

    fn draw_custom(
        &mut self,
        _tag: u32,
        row: &PlacedRow,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) {
        let ids: &[FocusId] = match row.id {
            1 => &[KEY_A, KEY_B],
            _ => &[KEY_C],
        };
        ui.with_draw_context(|cx| {
            for &id in ids {
                cx.register_focus(id);
            }
        });
        if row.id == 2 {
            let key = Rect::new(frame.left, row.top + 5.0, 20.0, 20.0);
            self.key = Some(key);
            frame.tooltip("Edit", key, Some(KEY_C));
        }
    }
}

/// A frame of the Servers page drawn by `hooks`, with `input` and `pad`.
fn line_frame(h: &mut Harness, hooks: &mut Line, input: InputState, pad: GamepadNav) {
    h.frame_hooked(input, pad, hooks);
}

fn pad_side(right: bool) -> GamepadNav {
    GamepadNav {
        dpad_left: !right,
        dpad_right: right,
        ..GamepadNav::default()
    }
}

#[test]
fn a_gamepad_walks_a_custom_rows_keys_along_its_line() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Line::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    let idle = InputState::default();
    line_frame(&mut h, &mut hooks, idle.clone(), GamepadNav::default());
    // From the page list, right lands on the row's first key.
    h.ui.focus.focus(h.state.nav_id(1));
    line_frame(&mut h, &mut hooks, idle.clone(), pad_side(true));
    assert_eq!(h.focused(), Some(KEY_A));
    line_frame(&mut h, &mut hooks, idle.clone(), pad_side(true));
    assert_eq!(h.focused(), Some(KEY_B));
    // Past the last key, right goes nowhere.
    line_frame(&mut h, &mut hooks, idle.clone(), pad_side(true));
    assert_eq!(h.focused(), Some(KEY_B));
    line_frame(&mut h, &mut hooks, idle.clone(), pad_side(false));
    assert_eq!(h.focused(), Some(KEY_A));
    // Left of the first key is the page list.
    line_frame(&mut h, &mut hooks, idle.clone(), pad_side(false));
    assert_eq!(h.focused(), Some(h.state.nav_id(1)));
}

#[test]
fn down_from_any_key_of_a_custom_row_lands_on_the_next_rows_first() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Line::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    let idle = InputState::default();
    line_frame(&mut h, &mut hooks, idle.clone(), GamepadNav::default());
    h.ui.focus.focus(KEY_B);
    let down = GamepadNav {
        dpad_down: true,
        ..GamepadNav::default()
    };
    line_frame(&mut h, &mut hooks, idle.clone(), down);
    assert_eq!(h.focused(), Some(KEY_C));
    let up = GamepadNav {
        dpad_up: true,
        ..GamepadNav::default()
    };
    line_frame(&mut h, &mut hooks, idle.clone(), up);
    assert_eq!(h.focused(), Some(KEY_A));
    // B steps back to the page list too.
    h.ui.focus.focus(KEY_B);
    let b = GamepadNav {
        east: true,
        ..GamepadNav::default()
    };
    line_frame(&mut h, &mut hooks, idle, b);
    assert_eq!(h.focused(), Some(h.state.nav_id(1)));
}

#[test]
fn a_text_key_in_a_custom_row_keeps_the_arrow_keys() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Line::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    line_frame(
        &mut h,
        &mut hooks,
        InputState::default(),
        GamepadNav::default(),
    );
    h.ui.focus.focus(KEY_B);
    let arrow = InputState {
        key_left: true,
        ..InputState::default()
    };
    line_frame(&mut h, &mut hooks, arrow, GamepadNav::default());
    assert_eq!(h.focused(), Some(KEY_B), "the caret's");
    // A gamepad still steps.
    line_frame(&mut h, &mut hooks, InputState::default(), pad_side(false));
    assert_eq!(h.focused(), Some(KEY_A));
    // A plain key takes the arrows for the view.
    let arrow = InputState {
        key_right: true,
        ..InputState::default()
    };
    line_frame(&mut h, &mut hooks, arrow, GamepadNav::default());
    assert_eq!(h.focused(), Some(KEY_B));
}

#[test]
fn a_custom_row_asks_for_a_tooltip_on_hover_and_on_focus() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Line::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    let idle = InputState::default();
    line_frame(&mut h, &mut hooks, idle.clone(), GamepadNav::default());
    assert!(tip(&h).is_none());
    let key = hooks.key.expect("drawn");
    // The page has not scrolled, so its space is the screen's.
    let (x, y) = centre(key);
    let at = InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    line_frame(&mut h, &mut hooks, at, GamepadNav::default());
    let (rect, words) = tip(&h).expect("a tooltip");
    assert_eq!(words, ["Edit"]);
    assert!(rect.bottom() <= key.y, "above the key: {rect:?} {key:?}");
    // Focused from the keyboard, it shows without the pointer.
    line_frame(&mut h, &mut hooks, idle.clone(), GamepadNav::default());
    assert!(tip(&h).is_none());
    h.ui.focus.focus(KEY_C);
    h.ui.focus.set_focus_visible(true);
    line_frame(&mut h, &mut hooks, idle, GamepadNav::default());
    assert_eq!(tip(&h).expect("a tooltip").1, ["Edit"]);
}

#[test]
fn a_custom_rows_tooltip_sits_over_its_key_on_a_scrolled_page() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Tall {
        revealed: true,
        tops: Vec::new(),
        key: None,
    };
    let pad = GamepadNav::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    h.state.reveal(40);
    for _ in 0..60 {
        h.frame_hooked(InputState::default(), pad, &mut hooks);
    }
    let scroll = h.state.page_scroll();
    assert!(scroll > 0.0, "the reveal scrolled the page");
    h.ui.focus.focus(KEY_LAST);
    h.ui.focus.set_focus_visible(true);
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    let key = hooks.key.expect("drawn");
    let on_screen = key.y - scroll;
    let (rect, words) = tip(&h).expect("a tooltip");
    assert_eq!(words, ["Last"]);
    assert!(
        rect.bottom() <= on_screen && rect.bottom() > on_screen - 20.0,
        "just above the key on the screen: {rect:?} {on_screen}"
    );
}

#[test]
fn a_focused_custom_row_is_still_drawn_once_scrolled_away() {
    let mut h = Harness::new(HOOKED);
    let mut hooks = Tall {
        revealed: true,
        tops: Vec::new(),
        key: None,
    };
    let pad = GamepadNav::default();
    assert!(h.state.show_page(&HOOKED, "servers"));
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    hooks.tops.clear();
    h.frame_hooked(InputState::default(), pad, &mut hooks);
    assert!(
        !hooks.tops.iter().any(|(id, _)| *id == 40),
        "out of view, the last row is not drawn"
    );
    // Focus on its key keeps it drawn, so the key keeps the focus.
    h.ui.focus.focus(KEY_LAST);
    for _ in 0..3 {
        hooks.tops.clear();
        h.frame_hooked(InputState::default(), pad, &mut hooks);
    }
    assert_eq!(h.state.page_scroll(), 0.0);
    assert!(hooks.tops.iter().any(|(id, _)| *id == 40));
    assert_eq!(h.focused(), Some(KEY_LAST));
}

#[test]
fn a_slider_keeps_the_gamepads_left_and_right() {
    let mut h = Harness::new(SCHEMA);
    h.idle();
    h.focus("video.gamma");
    let field = h.field("video.gamma");
    h.pad(pad_side(false));
    assert_eq!(
        h.focused(),
        Some(field),
        "the slider's, not the page list's"
    );
    assert!(h.values.number("video.gamma") < 1.0);
    h.pad(pad_side(true));
    h.pad(pad_side(true));
    assert_eq!(h.focused(), Some(field));
    assert!(h.values.number("video.gamma") > 1.0);
}

#[test]
fn a_masked_text_setting_draws_bullets_and_keeps_plaintext() {
    static FIELDS: &[Setting] = &[Setting::text("auth.secret", "Secret", "hunter2")
        .mono()
        .masked()];
    static SECRET_SCHEMA: SettingsSchema = SettingsSchema::new(&[SettingsTab::new(
        "auth",
        "Auth",
        &[SettingsPage::new(
            "creds",
            "Credentials",
            &[SettingsSection::new("Auth", FIELDS)],
        )],
    )]);
    let mut h = Harness::new(SECRET_SCHEMA);
    h.idle();
    assert_eq!(h.values.text("auth.secret"), "hunter2");
    assert!(
        !h.list.texts.iter().any(|t| t.content == "hunter2"),
        "plaintext secret must not be drawn"
    );
    assert!(
        h.list.texts.iter().any(|t| t.content == "•••••••"),
        "masked setting must draw bullets"
    );
}
