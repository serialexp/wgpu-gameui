Touch top bar. **Aliases:** app bar, navigation bar, header, title bar. Mobile only — desktop uses MenuBar / DockPanel headers.

```jsx
<AppBar safeTop={47} title="Sessions" subtitle="studio-mbp · 3 running" status={<StatusDot tone="ok" />}
  leading={[{ id: "menu", glyph: "☰", label: "Menu" }]}
  trailing={[{ id: "new", glyph: "+", label: "New session", tone: "accent" }]} />
```

Actions are cells cut into the bar (full height, seam-divided, sink on press) — never floating keys. Title stays centred regardless of side-slot counts. Keep to ≤2 actions per side. The OS status bar belongs to the OS — pass its inset as `safeTop`, never draw one.
