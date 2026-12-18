Command palette — every action by name. The app owns the shortcut (Ctrl+K and Ctrl+Shift+P) and the `open` flag.

```jsx
<CommandPalette open={open} onClose={() => setOpen(false)} onRun={run} recent={["bake", "frame"]}
  commands={[{ id: "save", label: "Save", group: "file", keys: ["Ctrl", "S"] }, { id: "paste", label: "Paste", group: "edit", disabled: true, reason: "Clipboard is empty" }]} />
```

- Empty query: *recent* first, then commands by `group` (mono caps headers). Typing: one flat list ranked by fuzzy match; the group moves to a right-hand tag.
- Matching: substring beats scattered letters, word starts beat mid-word; `keywords` match without highlighting.
- ↑/↓ (PageUp/PageDown by 8) skip disabled rows and don't wrap; ↵ runs and closes; Esc clears the query first, then closes; clicking outside closes.
- Active row is accent (like a hovered menu row); the footer shows its `hint` and the key legend.
- Opens instantly near the top of the window, no dim — it is a transient sheet like a menu, not a dialog. Keyboard scrolling is instant.
- Disabled commands stay listed with `reason` as tooltip — hide a command only when it can never apply in the current context.
