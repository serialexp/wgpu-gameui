Undo history — the undo stack as a list, for a dock tab beside Console. The app owns the stack, `index` and Ctrl+Z.

```jsx
<UndoHistory steps={steps} index={index} savedAt={savedAt} base="Opened Level_01.scene"
  onJump={i => undoRedoTo(i)} onClear={clearHistory} />
```

- Row 0 is the opened state (italic). Rows 1..n are steps, oldest first. `index` = steps applied.
- The current row uses the list selection style (accent while the list has focus). Rows after it are the redo tail, dimmed, with a 2px accent cut under the current row.
- Click a row, or ↑/↓/Home/End while focused, to jump there. Toolbar ↶ ↷ step once. Ctrl+Z / Ctrl+⇧+Z belong to the app — they just change `index`.
- Linear history: a new edit after undoing drops the redo tail. No branches.
- Merging is the app's job (repeated nudges, one brush stroke) — pass `n` and the row shows ×n. Undoing a merged step undoes all of it.
- `savedAt` puts a `saved` tag on that row; whenever `index` differs, the toolbar shows the unsaved dot. Set `savedAt` to null when the saved state is dropped from history.
- Use the command's own `label` and `glyph` so history, palette and menus name actions the same way. `target · summary` goes in mono after the label; time is on hover.
