Touch master–detail and forms: **SplitView** (two panes / push), **FormField** (field row) and **SaveBar** (dirty footer). Mobile & tablet only — desktop uses Splitter + SettingRow.

```jsx
<SplitView showDetail={!!sel} masterWidth={300}
  master={<><AppBar title="Providers" leading={[{ id: "b", glyph: "caret-left", label: "Settings", onClick: back }]} trailing={[{ id: "n", glyph: "plus", label: "New provider", tone: "accent" }]} />
    <div style={{ overflow: "auto" }}>{providers.map(p => <ListRow … selected={p.id === sel} trailing="chevron" onClick={() => setSel(p.id)} />)}</div></>}
  detail={<><AppBar title={p.label} leading={[{ id: "b", glyph: "caret-left", label: "Providers", onClick: () => setSel(null) }]} trailing={[{ id: "m", glyph: "dots-three", label: "Provider actions" }]} />
    <div style={{ overflow: "auto" }}><ListSection variant="caption" title="General">
      <FormField label="Label" help="What the session picker calls it."><TextField value … /></FormField>
      <FormField inline label="Enabled" help="…"><Switch on={…} onChange={…} /></FormField>
    </ListSection></div>
    <SaveBar dirty={dirty} onRevert={revert} onSave={save} /></>} />
```

- A settings sub-page (Providers, Accounts) is a pushed full screen, not a Modal — it gets the AppBar, so it respects the safe area and has a ‹ back cell.
- Stacked, the list rows carry `trailing="chevron"`; side by side, the open item is `selected` and the chevron can stay (it reads as "opens on the right").
- Item actions: create = AppBar `+` on the list; Duplicate / Make default / Delete = a TouchSheet from the detail's ⋯ cell. Never a 2×2 key grid under the list.
- Save / Revert appear only when there are unsaved edits, as a SaveBar docked to the bottom of the detail pane. No disabled Save key at rest.
- Fixed choices (Kind, Reasoning effort) are a ListRow with the value as `meta` and a chevron that pushes a picker step — not a Dropdown. Booleans are inline FormFields with a Switch, never a checkbox.
