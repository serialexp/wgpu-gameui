MenuSheet at the cursor; closes on Escape, outside mousedown, activation.

```jsx
{ctx && <ContextMenu x={ctx.x} y={ctx.y} items={items} onClose={() => setCtx(null)} />}
```

- Parent must be position: relative; x/y are relative to it.
- Opens down-right of the cursor. Near the right/bottom edge it flips left/up so the opposite corner sits at the cursor — it never covers the pointer or slides under it. Kept 8px inside the container.
