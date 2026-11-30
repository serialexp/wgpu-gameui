use std::collections::BTreeMap;

use super::schema::{Setting, SettingDefault, SettingsPage, SettingsSchema, SettingsTab};
use crate::widgets::binding::Binding;

/// A setting's value as it is now.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    /// Text, a [`Choice`](crate::SettingKind::Choice) or a dropdown's
    /// option value.
    Text(String),
    /// A toggle's state.
    Flag(bool),
    /// A number or slider's value.
    Number(f64),
    /// A binding's control.
    Binding(Binding),
}

impl From<bool> for SettingValue {
    fn from(flag: bool) -> Self {
        SettingValue::Flag(flag)
    }
}
impl From<f64> for SettingValue {
    fn from(number: f64) -> Self {
        SettingValue::Number(number)
    }
}
impl From<&str> for SettingValue {
    fn from(text: &str) -> Self {
        SettingValue::Text(text.to_owned())
    }
}
impl From<String> for SettingValue {
    fn from(text: String) -> Self {
        SettingValue::Text(text)
    }
}
impl From<Binding> for SettingValue {
    fn from(binding: Binding) -> Self {
        SettingValue::Binding(binding)
    }
}

impl SettingValue {
    fn of(default: SettingDefault) -> Option<Self> {
        match default {
            SettingDefault::Text(text) => Some(SettingValue::Text(text.to_owned())),
            SettingDefault::Flag(flag) => Some(SettingValue::Flag(flag)),
            SettingDefault::Number(number) => Some(SettingValue::Number(number)),
            SettingDefault::Binding(binding) => Some(SettingValue::Binding(binding)),
            SettingDefault::None => None,
        }
    }

    fn same_type(&self, other: &SettingValue) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// What a value must be to be kept for one setting.
#[derive(Clone, Debug)]
struct Rule {
    default: SettingValue,
    /// `(min, max, decimals)` for numbers.
    range: Option<(f64, f64, u8)>,
    /// The option values a static choice or dropdown accepts.
    options: Option<Vec<String>>,
}

/// The values of a [`SettingsSchema`], keeping only what differs from each
/// setting's default.
///
/// Keeping only the differences is what makes "3 changed from default"
/// countable and lets a row show its reset button. It also keeps the app's
/// file to what the player chose, so a default changed in a later version
/// moves with it instead of being frozen into everyone's file.
///
/// ```
/// # use wgpu_gameui::{Setting, SettingsPage, SettingsSchema, SettingsSection, SettingsTab, SettingsValues};
/// # static ROWS: &[Setting] = &[Setting::toggle("video.vsync", "VSync", true)];
/// # static SCHEMA: SettingsSchema = SettingsSchema::new(&[SettingsTab::new("t", "T",
/// #     &[SettingsPage::new("p", "P", &[SettingsSection::new("", ROWS)])])]);
/// let mut values = SettingsValues::new(SCHEMA);
/// assert!(values.flag("video.vsync"));
/// assert!(values.set("video.vsync", false.into()));
/// assert_eq!(values.changed_count(), 1);
/// // Saving is the app's: write out what changed.
/// for (key, value) in values.changed() { let _ = (key, value); }
/// ```
///
/// The store copies what it needs from the schema when it is made, so it
/// holds no borrow of it.
#[derive(Clone, Debug, Default)]
pub struct SettingsValues {
    rules: BTreeMap<String, Rule>,
    changed: BTreeMap<String, SettingValue>,
}

impl SettingsValues {
    /// Every setting of `schema` at its default.
    pub fn new(schema: SettingsSchema) -> Self {
        let rules = schema
            .settings()
            .filter_map(|setting| {
                let default = SettingValue::of(setting.default)?;
                let rule = Rule {
                    default,
                    range: setting.range(),
                    options: setting
                        .options()
                        .map(|options| options.iter().map(|o| o.value.to_owned()).collect()),
                };
                Some((setting.key.to_owned(), rule))
            })
            .collect();
        Self {
            rules,
            changed: BTreeMap::new(),
        }
    }

    /// What `key` is set to: its default if untouched, `None` if the schema
    /// has no such setting (or it is an action).
    pub fn value(&self, key: &str) -> Option<&SettingValue> {
        self.changed
            .get(key)
            .or_else(|| self.rules.get(key).map(|rule| &rule.default))
    }

    /// `key`'s text; empty for a setting that is not text.
    pub fn text(&self, key: &str) -> &str {
        match self.value(key) {
            Some(SettingValue::Text(text)) => text,
            _ => "",
        }
    }

    /// Whether `key` is on; false for a setting that is not a flag.
    pub fn flag(&self, key: &str) -> bool {
        matches!(self.value(key), Some(SettingValue::Flag(true)))
    }

    /// `key`'s number; 0 for a setting that is not a number.
    pub fn number(&self, key: &str) -> f64 {
        match self.value(key) {
            Some(SettingValue::Number(number)) => *number,
            _ => 0.0,
        }
    }

    /// `key`'s binding; `None` for a setting that is not a binding.
    pub fn binding(&self, key: &str) -> Option<Binding> {
        match self.value(key) {
            Some(SettingValue::Binding(binding)) => Some(*binding),
            _ => None,
        }
    }

    /// Whether `key` differs from its default.
    pub fn is_changed(&self, key: &str) -> bool {
        self.changed.contains_key(key)
    }

    /// How many settings differ from their default.
    pub fn changed_count(&self) -> usize {
        self.changed.len()
    }

    /// How many of `page`'s settings do. A custom page counts none: its
    /// hooks report its own count.
    pub fn changed_on(&self, page: &SettingsPage) -> usize {
        page.settings()
            .filter(|setting| self.is_changed(setting.key))
            .count()
    }

    /// How many of `tab`'s settings do.
    pub fn changed_in(&self, tab: &SettingsTab) -> usize {
        tab.pages.iter().map(|page| self.changed_on(page)).sum()
    }

    /// The settings that differ from their default, by key, in key order.
    /// This is what an app saves.
    pub fn changed(&self) -> impl Iterator<Item = (&str, &SettingValue)> {
        self.changed
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    /// Set `key`, or put it back to its default when `value` is the default.
    ///
    /// A number is clamped to its setting's range and rounded to its
    /// decimals, so dragging a slider back to where it started counts as
    /// back. A value of the wrong type, a choice that is not one of its
    /// options, or a key the schema does not have is refused. Returns
    /// whether anything changed, so the app only saves when it did.
    pub fn set(&mut self, key: &str, value: SettingValue) -> bool {
        let Some(rule) = self.rules.get(key) else {
            return false;
        };
        if !value.same_type(&rule.default) {
            return false;
        }
        let value = match (value, rule.range) {
            (SettingValue::Number(number), Some((min, max, decimals))) => {
                SettingValue::Number(round(number.clamp(min, max), decimals))
            }
            (value, _) => value,
        };
        if let (SettingValue::Text(text), Some(options)) = (&value, &rule.options)
            && !options.iter().any(|option| option == text)
        {
            return false;
        }
        if value == rule.default {
            return self.changed.remove(key).is_some();
        }
        let was = self.changed.insert(key.to_owned(), value.clone());
        was != Some(value)
    }

    /// Put `key` back to its default. Returns whether it had been changed.
    pub fn reset(&mut self, key: &str) -> bool {
        self.changed.remove(key).is_some()
    }

    /// Put every setting on `page` back to its default. Returns whether any
    /// had been changed.
    pub fn reset_page(&mut self, page: &SettingsPage) -> bool {
        // A loop rather than `any`, which would stop at the first reset.
        let mut reset = false;
        for setting in page.settings() {
            reset |= self.reset(setting.key);
        }
        reset
    }

    /// Put every setting back to its default. Returns whether any had been
    /// changed.
    pub fn reset_all(&mut self) -> bool {
        let had = !self.changed.is_empty();
        self.changed.clear();
        had
    }

    /// Whether the store knows `setting` (it was made from its schema and the
    /// setting has a value).
    pub fn knows(&self, setting: &Setting) -> bool {
        self.rules.contains_key(setting.key)
    }
}

/// `value` rounded to `decimals` places.
fn round(value: f64, decimals: u8) -> f64 {
    let scale = 10f64.powi(i32::from(decimals));
    (value * scale).round() / scale
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::binding::KeyCode;
    use crate::{SettingOption, SettingsSection};

    const QUALITY: &[SettingOption] = &[
        SettingOption::new("low", "Low"),
        SettingOption::new("high", "High"),
    ];
    static VIDEO: &[Setting] = &[
        Setting::toggle("video.vsync", "VSync", true),
        Setting::slider("video.gamma", "Gamma", 1.0, 0.5, 2.0).decimals(2),
        Setting::number("video.fps", "FPS cap", 60.0, 30.0, 240.0, 10.0),
        Setting::choice("video.quality", "Quality", "high", QUALITY),
        Setting::text("video.name", "Profile", "default"),
    ];
    static CONTROLS: &[Setting] = &[
        Setting::binding("input.jump", "Jump", Binding::Key(KeyCode::Space)),
        Setting::dropdown_from("input.pad", "Gamepad", "", 1),
        Setting::action("input.reset", "Key bindings", "Reset all"),
    ];
    static TABS: &[SettingsTab] = &[
        SettingsTab::new(
            "game",
            "Game",
            &[SettingsPage::new(
                "video",
                "Video",
                &[SettingsSection::new("", VIDEO)],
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
    ];
    const SCHEMA: SettingsSchema = SettingsSchema::new(TABS);

    fn values() -> SettingsValues {
        SettingsValues::new(SCHEMA)
    }

    #[test]
    fn untouched_settings_read_their_defaults() {
        let v = values();
        assert!(v.flag("video.vsync"));
        assert_eq!(v.number("video.gamma"), 1.0);
        assert_eq!(v.text("video.quality"), "high");
        assert_eq!(v.binding("input.jump"), Some(Binding::Key(KeyCode::Space)));
        assert_eq!(v.changed_count(), 0);
        assert_eq!(v.value("input.reset"), None, "an action has no value");
        assert_eq!(v.value("nonesuch"), None);
    }

    #[test]
    fn only_what_differs_from_the_default_is_kept() {
        let mut v = values();
        assert!(v.set("video.vsync", false.into()));
        assert!(v.is_changed("video.vsync"));
        assert_eq!(v.changed_count(), 1);
        assert!(!v.flag("video.vsync"));
        assert!(!v.set("video.vsync", false.into()), "same value again");
        assert!(v.set("video.vsync", true.into()), "back to the default");
        assert_eq!(v.changed_count(), 0);
        assert!(!v.is_changed("video.vsync"));
    }

    #[test]
    fn what_the_schema_does_not_allow_is_refused() {
        let mut v = values();
        assert!(!v.set("nonesuch", true.into()));
        assert!(!v.set("video.vsync", 1.0.into()), "wrong type");
        assert!(!v.set("video.quality", "medium".into()), "not an option");
        assert!(!v.set("input.reset", true.into()), "actions store nothing");
        assert_eq!(v.changed_count(), 0);
        assert!(
            v.set("input.pad", "pad-2".into()),
            "runtime options are not checked"
        );
    }

    #[test]
    fn a_number_is_clamped_and_kept_to_its_decimals() {
        let mut v = values();
        assert!(v.set("video.gamma", 1.234.into()));
        assert_eq!(v.number("video.gamma"), 1.23);
        assert!(v.set("video.gamma", 9.0.into()));
        assert_eq!(v.number("video.gamma"), 2.0);
        assert!(v.set("video.fps", 64.4.into()));
        assert_eq!(v.number("video.fps"), 64.0);
        // 60.2 rounds to the default, so it counts as untouched.
        assert!(v.set("video.fps", 60.2.into()));
        assert!(!v.is_changed("video.fps"));
    }

    #[test]
    fn changes_are_counted_per_page_and_tab() {
        let mut v = values();
        v.set("video.vsync", false.into());
        v.set("video.quality", "low".into());
        v.set("input.jump", Binding::Key(KeyCode::Enter).into());
        assert_eq!(v.changed_on(&TABS[0].pages[0]), 2);
        assert_eq!(v.changed_in(&TABS[0]), 2);
        assert_eq!(v.changed_in(&TABS[1]), 1);
        assert_eq!(
            v.changed_on(&TABS[1].pages[1]),
            0,
            "a custom page counts none"
        );
        let keys: Vec<&str> = v.changed().map(|(key, _)| key).collect();
        assert_eq!(keys, ["input.jump", "video.quality", "video.vsync"]);
    }

    #[test]
    fn resetting_a_page_puts_every_setting_on_it_back() {
        let mut v = values();
        v.set("video.vsync", false.into());
        v.set("video.name", "speedrun".into());
        v.set("input.jump", Binding::Key(KeyCode::Enter).into());
        assert!(v.reset_page(&TABS[0].pages[0]));
        assert_eq!(v.changed_on(&TABS[0].pages[0]), 0);
        assert_eq!(v.changed_count(), 1, "other pages keep theirs");
        assert!(!v.reset_page(&TABS[0].pages[0]), "nothing left to reset");
        assert!(v.reset("input.jump"));
        assert!(!v.reset("input.jump"));
        v.set("video.vsync", false.into());
        assert!(v.reset_all());
        assert!(!v.reset_all());
    }
}
