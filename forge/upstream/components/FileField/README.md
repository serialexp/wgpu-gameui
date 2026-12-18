Asset/file value well with browse and clear keys plus a meta line.

```jsx
<FileField label="Albedo" file={{name:"brick_wall_02.ktx2",meta:"2048 × 2048 · BC7 · 4.1 MB"}} onBrowse={pick} onClear={clear} />
```

Clearing keeps the row — the panel must not reflow under the pointer.
