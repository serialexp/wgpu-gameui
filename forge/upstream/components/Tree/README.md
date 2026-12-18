Outliner tree, 22px rows.

```jsx
<Tree nodes={scene} selected={sel} onSelect={setSel} defaultOpen={{level:true}} />
```

- Wrap in ScrollArea for long lists.
- `disabled` nodes (locked, missing, no permission): dimmed label/glyph, never selected. A disabled group's caret still works — its children may be enabled.
