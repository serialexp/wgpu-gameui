Editable source: scripts, shaders, config. The Rust side is `ui.text_area_syntax(id, buf, placeholder, w, rows, &syntax)` with `SyntaxTheme` filled from `--syn-*`.

```jsx
<CodeEditor value={src} onChange={setSrc} language="lua" diagnostics={[{ line: 4, col: 9, severity: "error", message: "unknown global 'plyer'" }]}
  completions={[{ label: "spawn", kind: "function", detail: "(kind, x, y)" }]} />
```

- Same gutter and inks as CodeView, body size (12/18). The caret line gets a faint band and a brighter number.
- Tab / Shift-Tab indent and outdent (selected lines too). Enter keeps the indent and steps in after `{ ( [` (Lua: `then do else repeat function()`). Brackets and quotes auto-close; Backspace removes a pair or a whole indent step.
- Diagnostics: a wavy underline in the severity ink, a row wash, and a dot in the gutter. Hover either one for the message.
- Completion opens as you type a word (or on Ctrl-Space) and offers your items, the language's keywords and the document's identifiers. ↑/↓ to move, Enter/Tab to accept, Esc to close. Accepting a function inserts `()` with the caret between.
- Implementation: build it in-house. Don't vendor or port third-party editor code; tree-sitter (MIT) stays, and permissive (MIT/Apache) crates like `ropey` are fine as plain dependencies. Draw with wgpu-gameui, use tree-sitter for highlighting, and an LSP client for diagnostics and completion.
- Status strip: error/warning counts (click to jump to the next one), Ln/Col, indent, language. Turn it off with `status={false}` when the host already has a status bar.
