Add-node popup. NodeCanvas opens it for you when given a `library` — use it directly only in a custom host.

```jsx
<NodeSearch x={240} y={120} library={templates} from={{ side: "out", type: "float" }} onPick={(tpl, port) => add(tpl, port)} onClose={close} />
```

- Opened by Tab (at the cursor), double-click on empty canvas, or dropping a fresh wire on empty canvas.
- **Short lists show whole.** ≤ `threshold` (12) candidates: grouped by category, no search field — arrow keys or click. Longer: a focused search well, unfiltered grouped list underneath, typing ranks by title prefix › word prefix › substring › tags/group, match tinted accent.
- With `from` the list holds only nodes with a compatible port on the far side; each row names that port (`→ Fac ●`), exact type preferred over a conversion. Reroute is offered first. The header says what the wire `takes`/`gives`.
- The picked node lands with that port on the drop point and the wire plugged in.
- Row swatch = the node's category header tint.
