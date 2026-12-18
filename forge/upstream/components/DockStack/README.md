Container that fills a dock with `DockSection`s — see `DockSection.prompt.md` for usage.

```jsx
<DockStack>
  <DockSection title="Projects" weight={1}>…</DockSection>
  <DockSection title="Sessions" weight={1.4}>…</DockSection>
  <DockSection title="Details" fixed defaultCollapsed pad>…</DockSection>
</DockStack>
```

- Needs a parent with a definite height (a DockPanel body works).
- Dragging a splitter converts every expanded section's weight to its current pixel height, so other sections hold still.
