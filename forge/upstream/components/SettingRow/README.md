One typed setting. Usually rendered by `SettingsPanel` from a schema; use it directly only for a one-off preferences section.

```jsx
<SettingRow setting={{ key: "viewport.fov", label: "Field of View", type: "slider", min: 30, max: 120, precision: 0, unit: "°", default: 60 }} value={v} onChange={(k, x) => set(k, x)} />
```

Controls by type:
- `toggle` uses a Switch, right-aligned.
- `number` uses a NumberField.
- `slider` uses a Slider with a mono readout.
- `enum` uses a Dropdown.
- `choice` uses SegmentedTabs; keep it to 3 options or fewer.
- `text` uses a TextField.
- `path` uses a mono TextField plus a `…` browse key. The key opens FileDialog (folder mode by default; `pathKind: "file"` + `accept` for files). Inside SettingsPanel pass `fs` to the panel — the dialog opens over it. Standalone, pass `fs` to SettingRow. No `fs` → the key is disabled.
- `color` uses a swatch plus a hex field. Click the swatch (or Enter/Space) to open a ColorPicker popover under it; edits apply live. Esc, × or clicking outside closes. Values are `#rrggbb`.
- `keybind` uses a well that shows Keycaps. Click it (or press Enter) to record a shortcut; Esc cancels.

A changed setting (value ≠ `default`) shows a glowing `--accent-dirty` dot in the gutter, its label brightens, and a ↺ key resets it. There is no Apply step: settings take effect as you change them. `restart: true` adds an amber RESTART tag. `disabled` dims the row and shows `reason` as its tooltip.
