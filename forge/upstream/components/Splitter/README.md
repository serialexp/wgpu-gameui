6px resize track with a 2×26 grip that glows while dragging.

```jsx
<Splitter onDrag={e => setW(e.clientX - left)} />
```

Listeners live on window so a fast drag cannot outrun it.
