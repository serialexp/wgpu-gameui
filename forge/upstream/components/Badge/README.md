Sunken mono chip. **Aliases:** chip, tag, pill, label, state chip, hue chip, well chip.

```jsx
<Badge tone="stale">stale</Badge>
<Badge hue={290}>claude · opus</Badge>
```

`tone` = asset/document state (draft, baked, stale, error, live). `hue` = identity (model, project, owner) — pick one hue per identity and keep it stable. Same size everywhere. Resting state — not clickable (FilterChip toggles; CountBubble counts).
