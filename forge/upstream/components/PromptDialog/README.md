Ask for one short value — a name, a path, a number of copies.

```jsx
<PromptDialog title="Rename layer" label="Name" defaultValue={layer.name} okLabel="Rename"
  description="Scripts that reference this layer by name will need updating."
  hint="Letters, numbers, spaces and _ only."
  validate={v => names.includes(v) ? "A layer with that name already exists" : null}
  onSubmit={rename} onCancel={close} />
```

Errors appear after the first edit, not on open. Rename-in-place (F2 in a list) beats a prompt when the value is visible in a row.
