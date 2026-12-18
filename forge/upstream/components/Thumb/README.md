Leading visual for list/tree rows — replaces the bare glyph.

```jsx
<Thumb src={p.icon} name={p.name} />        // image, falls back to monogram
<Thumb name="claude-code-ui" />             // "CC" on a stable hashed-hue plate
<Thumb color="#b35a3a" />                   // material / layer swatch
<Thumb slot />                              // hatched "image goes here"
```

In ListView/Tree pass `thumb: { … }` on the item instead of `glyph`. Size 14 in 22px rows, 26 in two-line rows. Use one kind per list; mix only as fallback (image → monogram).
