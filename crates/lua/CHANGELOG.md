# Changelog

## 0.10.0 (2026-12-30)

### BREAKING CHANGES

- feat!: forge banner, skeleton and slim progress bar
- fix(text)!: measuring text asks for its font, and font handles clone for free
- fix(lua)!: a click in a Lua UI reaches only the widget on top

### Bug Fixes

- measure text in the theme's font, and free a drag whose widget is gone

### Refactoring

- register the bindings per area

### Styles

- rustfmt

## 0.9.0 (2026-12-22)

### Features

- add wgpu-gameui-lua crate with Ui* bindings and hot-reloading host
- expose ImageState inspection accessors and clamp_nine_slice_border
- expose ImageState::nine_slices_mut for tests
- add with_tree_state helper for host outliner bridges

