Touch lists and sheets: **ListSection** (group), **ListRow** (row), **TouchSheet** (modal picker / form). Mobile & tablet only — desktop uses ListView, Tree, Modal. Put `data-density="touch"` on the app root.

```jsx
<ListSection title="gothab" caption="~/Projects/gothab" leading={<Thumb size={22} name="gothab" />}
  action={<Key tone="ghost" size={32} title="New conversation in gothab" onClick={…}><Icon name="plus" size={16} /></Key>}
  fold={{ count: 4, open, onToggle }}>
  <ListRow status={<StatusDot tone="running" size={8} />} title="Gothab runner costs" subtitle="@wise-falcon · Claude · Opus" meta="3h" onClick={…} />
</ListSection>

<TouchSheet title="New conversation" onClose={close}>
  <ListRow leading={<Thumb size={22} name={p} />} title={p} subtitle={path} meta="Change" trailing="chevron" onClick={pickProject} />
  <ListSection variant="caption" title="Provider" caption="tap to start">
    {providers.map(v => <ListRow key={v.id} leading={<Thumb size={14} color={v.colour} />} title={v.label} meta={v.model} onClick={() => start(v)} />)}
  </ListSection>
</TouchSheet>
```

- **Section headers:** `bar` (44pt, opaque, sticky) for top-level groups in a scrolling list; `caption` (28px mono caps, 10px above) inside sheets and settings. A bar header must be opaque — rows scroll under it.
- **Create in place:** a group's “+” lives in its header `action`, so the group is pre-chosen. The screen-level “+” is an AppBar trailing cell (`tone: "accent"`). Never a full-width “New…” key under the bar.
- **Rows:** 44pt single-line, 60pt with subtitle. One tap does the thing — a provider row starts the session; no separate confirm. `trailing="chevron"` only when the tap pushes a step; `"check"` marks the current pick in a picker step.
- **Status column:** pass `status` on every row of a list (null for idle) so titles stay aligned. Waiting-for-input rows use `meta="needs you" metaTone="warn"`.
- **Sheet steps:** swap `title`/children and pass `onBack` — don't open a second sheet. Step-specific actions (Reload) go in `trailing`; rare ones (Browse…) are the last row with a chevron.
- **Layout:** `auto` gives a centred form card on tablet, a bottom sheet on phone. Respect safe areas via `safeTop` / `safeBottom`.
