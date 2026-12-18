Phosphor icon. The webfont comes from `tokens/icons.css`, so any page that links `styles.css` already has it.

```jsx
<IconKey glyph="folder-open" title="Open…" />        // every glyph/icon prop takes a Phosphor name
<Button icon="floppy-disk">Save</Button>
<ToolRail tools={[{ id: "move", glyph: "arrows-out-cardinal", label: "Move" }]} />
<IconKey glyph="eye:fill" held />                     // name:weight — regular · bold · fill
<Icon name="warning" size={12} />                     // standalone
```

Plain HTML: `<i class="ph ph-play"></i>`, `ph-bold`, `ph-fill`. Look up names at phosphoricons.com.
