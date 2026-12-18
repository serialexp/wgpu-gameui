Stacked usage bars. Share hover with a Table by index:

```jsx
const [hot, setHot] = useState(null);
<BarChart bars={windows} series={[
  { name: "Input", colour: "oklch(0.68 0.1 230)" },
  { name: "Thinking", colour: "oklch(0.68 0.1 300)", estimated: true },
  { name: "Cache read", colour: "var(--ink-glyph)" },
]} format={fmtTokens} hovered={hot} onHover={setHot} />
<Table rows={rows} hovered={rows[hot]?.id} onHover={id => setHot(rows.findIndex(r => r.id === id))} … />
```

Built-in behaviour: thirds gridlines on a nice max, adaptive x labels, outlier break, 2px floor for tiny bars, zero ticks, empty / all-zero captions. Up to ~8 series; one may be neutral ink.

Line over bars (e.g. thinking % per day) — its own right axis, null breaks the line:

```jsx
<BarChart bars={days} series={series} format={fmtTokens}
  overlay={{ values: days.map(d => d.thinkingShare), max: 1, format: v => Math.round(v * 100) + "%", colour: "oklch(0.84 0.09 300)", label: "Thinking share" }} />
```

Overlay paint spec: right gutter sized like the left; labels at ⅓, ⅔, max and 0, left-aligned 6px past the plot, in the overlay colour at 85%. Line = 3.5px rgba(0,0,0,0.6) halo + 1.5px colour, miter/bevel as LineChart, through bar centres; null breaks it. Dots r 2.5 + 1px dark ring; hovered bar r 3.5 + --ink-value ring. Value clamps to 0..max. Legend: line+dot swatch, label, "right axis" caption; hovering it fades bars to 25% (and series hover fades the overlay). Tooltip row after Total: 10×2 swatch, label, value in the overlay colour ("—" if null).
