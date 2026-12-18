Drop-up detail for a StatusBar zone. Pass a zone as `{ id, content, detail }` and it becomes a button that opens `detail` above itself.

```jsx
<StatusBar right={[
  { id: "fps", content: "60 fps", detail: <StatusDetail title="Frame time" meta="16.6 ms avg"
      rows={[{ label: "min", value: "14.2 ms" }, { label: "max", value: "31.8 ms", tone: "warn" }]}
      spark={frameTimes} budget={16.7} sparkUnit=" ms" /> },
  { id: "mem", content: "mem 5.1 GB", detail: <StatusDetail title="Memory" meta="5.1 / 16 GB" total={16}
      stack={[{ label: "Textures", value: 2.4, display: "2.4 GB", hue: 230 }, { label: "Meshes", value: 1.1, display: "1.1 GB", hue: 160 }]} /> },
]} />
```

Left zones' drop-ups align left, right zones align right. Keep them glanceable (≤ ~8 rows); link out to a panel for anything more.
