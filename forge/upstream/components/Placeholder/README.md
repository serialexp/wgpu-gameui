Marks where real content will go while designing.

```jsx
<Placeholder label="Level preview · 16:9" />
<Placeholder kind="image" ratio="1 / 1" width={64} label="" />
<Placeholder kind="text" label="Description" lines={3} />
```

Static on purpose — use Skeleton for "loading". For a tiny empty slot inside a row, use `<Thumb slot />`.
