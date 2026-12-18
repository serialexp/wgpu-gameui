Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives.

```jsx
const [method, setMethod] = React.useState("Squash and merge");
<SplitButton variant="primary" onClick={() => merge(method)} menuTitle="merge method"
  items={["Squash and merge", "Rebase and merge", "Create a merge commit"].map(label => ({ label, radio: label === method }))}
  onSelect={setMethod}>{method}</SplitButton>
```

- **One action, a few ways to do it.** The main half is the way used most; the menu holds the others. Different actions are separate Buttons, not a split key.
- **Two kinds of pick.** A preference (merge method, export format) switches the main half and is marked `radio` in the menu, so the label always says what a press will do. A one-off (Save as…) runs straight from the menu and leaves the main half alone.
- **Tones:** primary for the surface's single commit action, default otherwise, danger when every option destroys. No ghost: the seam needs a face.
- **Disabled:** `disabled` turns off both halves; `menuDisabled` only the ▾ half. Disable rows that can't apply here with a `reason` rather than dropping them, as in every MenuSheet.
- The menu opens below, lined up with the right edge (`align="start"` for the left), and closes on pick, outside press or Esc. The ▾ half stays held while it's open.
