Hotkey cheatsheet — every shortcut on one sheet. The app owns the opening key (`?` or Ctrl+/) and the `open` flag.

```jsx
<HotkeySheet open={open} onClose={() => setOpen(false)} groups={HotkeySheet.fromSchema(SCHEMA, values)}
  onEdit={id => openSettings("keymap", id)} />
```

- Build `groups` from the SettingsPanel schema with `HotkeySheet.fromSchema(schema, values)` so the sheet and the Keymap tab never disagree. One group per section, the page as scope.
- Groups flow into ~208px columns; a group never splits across columns.
- Type to filter by label, group or key text (`ctrl s`, `ctrl+s`). Esc clears the filter first, then closes; clicking outside closes.
- Hold Ctrl / Shift / Alt / Cmd: only bindings with exactly those modifiers stay bright, the rest dim. A "holding" tag shows what's held.
- Changed bindings show the settings dot. Two actions on the same keys get a warn `!` (tooltip names the other) and a clash count in the footer.
- With `onEdit`, rows are clickable and the footer has "Edit Keymap…" — jump to the binding in SettingsPanel. Without it the sheet is read-only.
- Shortcuts follow the Keycap rule shared with CommandPalette and menus: flat keys in rows, raised caps only in the footer legend.
- Same sheet surface and placement as CommandPalette — no dim. The palette finds a command by name; the sheet teaches the keyboard.
