Stacked, collapsible sections inside a dock — use whenever a sidebar holds more than one list or block (Projects + Sessions, Outliner + Layers). Replaces ad-hoc caption text between lists.

```jsx
<DockPanel width={244} tabs={["Projects", "Disk"]} value="Projects">
  <DockStack>
    <DockSection title="Projects" count={24} weight={1}
      toolbar={<SearchField value={q} onChange={setQ} placeholder="Search projects…" />}>
      <ListView items={projects} selected={p} onSelect={setP} highlight={q} />
    </DockSection>
    <DockSection title="Sessions" count={12} weight={1.4} actions={<IconKey glyph="+" size={17} tone="ghost" title="New session" />}>
      <ListView items={sessions} selected={s} onSelect={setS} twoLine />
    </DockSection>
  </DockStack>
</DockPanel>
```

- Header: 22px raised bar, two-line top edge (#0a0b0d dark line + 7% white inset), ▾ chevron, 9px mono caps title tracked 0.16em, mono count, ghost 17px keys on the right. Click anywhere but the keys to collapse.
- `toolbar`: recessed strip under the header for search/scope/filters — keeps controls visually owned by their section.
- In `DockStack`: expanded sections share height by `weight`; a 6px `Splitter` appears between two adjacent expanded ones; `fixed` sizes to content; `minHeight` (body, default 66px) clamps the splitter.
- Section vs Group vs PropertyGroup: DockSection splits a dock into panes; `Group` is a sunken card inside a pane; `PropertyGroup` is a header row inside the Inspector.
- Titles are nouns, Title Case in source (rendered caps): *Projects*, *Sessions*. Don't repeat the dock tab's name.
- Separate data sources (Projects vs Disk) are separate dock tabs, not a scope toggle — each tab's search filters only what's on screen.
