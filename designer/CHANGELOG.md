# Changelog

## 0.10.0 (2026-12-30)

### BREAKING CHANGES

- feat!: forge banner, skeleton and slim progress bar

### Features

- the renderer says when its text needs another frame

### Bug Fixes

- measure text in the theme's font, and free a drag whose widget is gone

## 0.7.0 (2026-11-30)

### BREAKING CHANGES

- chore(deps)!: wgpu 24 → 30

### Bug Fixes

- make a lost surface again rather than reconfigure it

## 0.6.0 (2026-11-19)

### BREAKING CHANGES

- refactor!: split into a workspace with crates/core and crates/media
- feat(theme)!: Overlay, a neutral smoked-glass theme, is the default

### Features

- theme designer and presets, and layer-safe retained hits
- pointer sense, and every pushed layer blocks the scene under it
- scripted UI scenarios, one host input mapping, Forge cursors
- a dock tab can carry a changed dot

### Refactoring

- name the Forge theme and chrome as constructors

