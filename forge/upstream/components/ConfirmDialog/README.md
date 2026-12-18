Ask before an action that's costly or can't be undone.

```jsx
<ConfirmDialog destructive title="Delete 3 prefabs?" confirmLabel="Delete" onConfirm={del} onCancel={close}>
  Instances in open levels become unlinked meshes. This can't be undone.
</ConfirmDialog>

<ConfirmDialog title="Save changes to harbor.lvl?" confirmLabel="Save" altLabel="Don't Save" onConfirm={save} onAlt={discard} onCancel={close} />
```

Label keys with the verb. Body names the consequence. If the action is undoable, skip the dialog and offer Undo in a Toast.
