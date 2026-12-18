//! Writes wgpu-gameui themes as CSS custom properties, for the web Forge
//! package (`web/packages/forge-solid`). The theme math is the Rust theme's
//! own ([`wgpu_gameui::ThemeSeeds`]); this crate only maps the Forge DS's
//! tokens onto it and prints CSS. See `docs/design/forge-web.md`, "Themes".

pub mod generate;
pub mod map;
pub mod parity;
pub mod sheet;
pub mod statics;
pub mod upstream;
pub mod value;
