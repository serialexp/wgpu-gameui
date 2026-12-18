Tell the user something happened; nothing to decide.

```jsx
<AlertDialog tone="error" title="Couldn't open level" detail={err.message} onClose={close}>
  city_block_07.lvl is locked by another editor.
</AlertDialog>
```

Title states the fact; body says what it means or what to do. Prefer a Toast when nothing is blocked.
