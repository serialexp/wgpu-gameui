mod schema;
#[cfg(test)]
mod tests;
mod values;
mod view;
mod window;

pub use schema::{
    Setting, SettingDefault, SettingKind, SettingOption, SettingsPage, SettingsSchema,
    SettingsSection, SettingsTab,
};
pub use values::{SettingValue, SettingsValues};
pub use view::{
    CustomFrame, CustomLayout, CustomPlan, CustomRow, PlacedRow, SETTINGS_SECTION_H,
    SETTINGS_SECTION_TOP, SettingsFrame, SettingsHooks, SettingsOutput, SettingsState,
    SettingsView, settings_section,
};
pub use window::{
    SETTINGS_WINDOW_MIN_SIZE, SETTINGS_WINDOW_SIZE, SettingsWindow, SettingsWindowState,
};
