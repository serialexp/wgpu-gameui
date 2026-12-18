Tall well with a drawn scrollbar. Three modes:

- **Gutter** (default) — 13px column with step keys; content is narrowed, never overlapped. Use for dense data.
- **overlay** — 9px thumb over the content, always visible. **The content reserves the space**: pad the right edge by `var(--scroll-gutter, 0px)` (ScrollArea sets it to 13px). Backgrounds/selection stay full-bleed; only text and keys move in.
- **overlay fade** — thumb hides when idle; `--scroll-gutter` is 0. Avoid by default — a hidden bar hides that the area scrolls.

```jsx
<ScrollArea height={176}><Tree nodes={n} /></ScrollArea>
<ScrollArea overlay height={240}>
  <div style={{ display: "flex", padding: "0 calc(8px + var(--scroll-gutter, 0px)) 0 8px" }}>Lamp_01<span style={{ marginLeft: "auto" }}>12m</span></div>
</ScrollArea>
```

ListView and Tree honour --scroll-gutter already; custom rows inside an overlay ScrollArea must too.
