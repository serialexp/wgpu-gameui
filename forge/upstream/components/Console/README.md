Log body for the bottom dock. Put it in a `DockPanel` tab; the dock owns the header and close.

```jsx
<DockPanel height={170} tabs={["Console", "Problems"]} value="Console">
  <Console lines={lines} onClear={() => setLines([])} />
</DockPanel>
```

- The columns are: chevron (only when `detail` is set), time (mono 10, dim), level (mono 9 caps, 34px), message (mono 10.5), a `×n` repeat bubble, and the source tag.
- Level colours the tag and message only. Warn and error rows also get a faint wash (`--log-warn-row`, `--log-error-row`). Never add an accent stripe or icon column.
- The level chips show a count of each level. Debug starts hidden. Search filters the message and source text and underlines the match.
- Consecutive identical lines collapse into one row with `×n`, showing the latest timestamp.
- The view follows the newest line while scrolled to the bottom. Scrolling up pauses it and shows a `↓ n new` key (accent when there are unseen lines). Clicking it jumps back. The jump is instant: following the tail is not a scroll settle.
- Rows with `detail` expand in place into a sunken, selectable well.
