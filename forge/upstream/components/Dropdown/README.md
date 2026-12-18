Well trigger opening a raised sheet list with a ✓ on the current value.

```jsx
<Dropdown label="Shading" options={["Standard Lit", "Unlit", { value: "Decal", disabled: true, reason: "Needs a projector" }]} value={v} onChange={setV} />
```

- `mixed` reads "Mixed".
- **Placement:** opens below; flips above when it doesn't fit below and there's more room above. See "Sheet placement" in the readme.
- **Disabled options** stay in the list (dimmed, no hover, click does nothing). Give a `reason` when one exists.
