Ordered, editable list for a settings page — servers, rules, language servers: entries where order matters (first match wins) and each one has more fields than a single SettingRow can hold. Lives on a custom `SettingsPanel` page under a `SettingSection`.

```jsx
<SettingSection title="Your servers" count={servers.length}
  action={<Key tone="ghost" pad="0 8px" faceStyle={{ height: "18px" }} onClick={add}>Add Server</Key>}
  description="Checked top to bottom. The first entry that lists a file's extension starts its server. Drag ⠿ to reorder.">
  <SettingList items={servers} editing={editId} onEdit={setEditId} onDone={() => setEditId(null)}
    onToggle={(id, on) => update(id, { on })} onReorder={move} onRemove={remove}
    renderRow={s => <>
      <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-dense)" }}>{s.cmd}</span>
      <SettingStatus tone={s.found ? "ok" : "waiting"} label={s.found ? "found" : "not installed"} detail={s.path} />
    </>}
    renderEditor={s => <>
      <SettingField label="Command" hint="Program, then its arguments." error={s.cmd ? null : "Command is empty."}>
        <TextField mono value={s.cmd} onChange={v => update(s.id, { cmd: v })} />
      </SettingField>
      <SettingField label="Root markers"><TagInput tags={s.roots} onChange={r => update(s.id, { roots: r })} /></SettingField>
    </>}
    empty={<EmptyState glyph="brackets-curly" title="No servers of your own" hint="The built-ins cover Rust, Go, Python and TypeScript." />} />
</SettingSection>
```

- **Collapsed row:** ⠿ drag grip · number · your summary (`renderRow`) · Switch (when the item has a boolean `on`) · ghost edit key. A row switched off dims its summary to 45% and keeps its place. Double-click the summary to edit.
- **Editing:** one entry at a time opens in place as a sunken well: a 24px header (number, caps title — *editing*, *new server* — and ▲ ▼ move keys), a `92px | 1fr` grid of `SettingField`s, and a footer strip with Remove (or *Discard* for an entry never saved), a mono note and Done. Values apply as they are typed; Done only closes. No Apply, no Cancel.
- **Order:** dragging shows a 2px accent slot line with glow where the entry will land; the dragged row drops to 35%. ▲ ▼ in the editor do the same one step at a time. Number entries (`numbered`, default) whenever order decides behaviour, and say so in the section `description`.
- **Problems:** show them, don't block. Put the fault in the summary (a danger `SettingStatus`: *1 problem* · *Not used until fixed.*) and, in the editor, as `SettingField` `error` lines under the control at fault. Never disable Done.
- **Status:** `SettingStatus` is the one status line — 6px StatusDot (no pulse), mono state word in its tone's ink (ok/idle muted, waiting warn, error danger, off caption), plain detail. Use it in rows and editors alike.
- **Section:** `SettingSection` is SettingsPanel's own 28px header, exported for custom pages: mono caps title, caption-ink `count`, ~18px ghost keys in `action`, an optional muted `description` line under the divider.
- Keep a list to the things a person orders by hand. A fixed set of switches is SettingRows; a list nobody reorders is a ListView.
