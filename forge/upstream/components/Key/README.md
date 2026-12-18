The press primitive — a face plate on a plinth; everything you press in Forge is a Key.

```jsx
<Key tone="accent" onClick={save}>Apply</Key>
```

`held` renders pressed permanently (that is how latches are built). `hollow` removes the dark plinth (keys inside wells/strips). `travel` 2px default; never animate with transforms.

Keyboard: any Key with `onClick` is Tab-reachable. Enter clicks; Space drops the face on keydown and clicks on keyup. Focus by keyboard draws a 1px accent outline 2px clear of the plinth (1px for `hollow` keys in strips) — a mouse click never leaves a ring. Pass `ring` when a parent owns focus (Checkbox does).
