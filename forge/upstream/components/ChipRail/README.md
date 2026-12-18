Touch dashboards: **ChipRail** (one scrolling row of filter chips) and **QuotaRow** (limit meter with pace tick).

```jsx
<div style={{ display: "flex", justifyContent: "space-between", padding: "0 16px" }}>
  <SegmentedTabs value={range} onChange={setRange} tabs={["30d", "90d"]} />
  <SegmentedTabs value={unit} onChange={setUnit} tabs={["Tokens", "Value"]} />
</div>
<ChipRail items={providers.map(p => ({ id: p.id, label: p.label, swatch: p.colour, figure: p.total }))} value={sel} onChange={setSel} />
<QuotaRow label="Claude · 7d" used={0.42} pace={0.78} caption="resets in 1d 13h 9m" />
```

- Filters on one line each: binary/ternary choices are SegmentedTabs side by side; open-ended sets (providers, tags) are one ChipRail. Never wrap chips onto 2–3 rows.
- ChipRail chips repeat the chart's series colour as the swatch so the filter doubles as the legend. Tapping a breakdown row toggles the same chip.
- QuotaRow pace = fraction of the window elapsed. Hide pace for windows that can reset any moment.
- Mono for figures and captions; labels stay sans.
