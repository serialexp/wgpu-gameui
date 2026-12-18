Full-width tabs — every tab gets an equal share of the bar. Use for a small, fixed set of views over one panel (Chat / Files / Diff); use DocumentTabs for open documents and SegmentedTabs for a mode switch inside a form.

```jsx
<SpanTabs value={tab} onChange={setTab} tabs={[
  { id: "chat", label: "Chat", glyph: "chat-text" },
  { id: "files", label: "Files", count: 12 },
  { id: "diff", label: "Diff", dirty: true },
  { id: "logs", label: "Logs", disabled: true, reason: "No run yet" },
]} />
```

Labels ellipsize rather than wrap; keep to ≤6 tabs.

Spacing: `tabPadding` (around each label, default `--tab-pad-x` 10px), `gap` (between tabs, `--tab-gap`), `inset` (strip edges, `--tab-strip-pad`). Same props on DocumentTabs; DockPanel uses `tabPadding` / `tabGap` / `tabInset`.
