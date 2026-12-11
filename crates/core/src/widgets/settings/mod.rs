mod page_list;
mod schema;
mod section;
#[cfg(test)]
mod tests;
mod values;
mod view;
mod window;

pub use page_list::{PageBadge, PageBadgeTone};
pub use schema::{
    PathKind, Setting, SettingDefault, SettingKind, SettingOption, SettingsPage, SettingsSchema,
    SettingsSection, SettingsTab,
};
pub use section::SettingSection;
pub use values::{SettingValue, SettingsValues};
pub use view::{
    CustomFrame, CustomLayout, CustomPlan, CustomRow, PlacedRow, SettingsFrame, SettingsHooks,
    SettingsOutput, SettingsState, SettingsView,
};
pub use window::{
    SETTINGS_WINDOW_MIN_SIZE, SETTINGS_WINDOW_SIZE, SettingsWindow, SettingsWindowState,
};
