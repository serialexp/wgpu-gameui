Read-only code: tool output, file excerpts, shader errors, diffs.

```jsx
<CodeView code={src} language="rust" start={120} marks={{ 134: "error" }} maxHeight={240} />
```

Geometry is agent-ui's `Row::Listing`: 12px pad, 30px right-aligned numbers in `--code-number`, 10px gap, dense mono (10.5/13). `size="body"` matches CodeEditor (12/18). Marks wash the full row, gutter included: `error`, `warning`, `added`, `removed`. The gutter is sticky, so numbers stay put while long lines scroll sideways.

Syntax inks are `--syn-*` (tokens/syntax.css), one per wgpu-gameui `SyntaxTheme` field. Cyan is never a syntax colour; it means caret and selection.
