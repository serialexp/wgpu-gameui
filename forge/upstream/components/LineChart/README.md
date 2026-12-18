Lines over a shared x axis, same frame as BarChart — use them side by side.

```jsx
<LineChart x={days.map(d => d.t)} time current format={v => Math.round(v * 100) + "%"} referenceY={1} referenceLabel="limit"
  series={[
    { name: "Weekly", colour: "oklch(0.68 0.1 230)", values: weekly, area: true },
    { name: "5-hour peak", colour: "oklch(0.68 0.1 160)", values: fiveHour, dots: true },
    { name: "Projected", colour: "oklch(0.68 0.1 230)", values: projected, estimated: true },
  ]} hovered={hot} onHover={setHot} />
```

Rules: one area fill per chart (the primary series); estimates dashed, never filled solid; null for missing samples — don't interpolate. Hover snaps to the nearest x and lists every series there ("—" where null). Series past ~2 points per px are reduced to min + max per column. Up to ~5 series.

## Paint spec (for native ports)

All px at 1x; colours are the series' oklch.

Frame — identical to BarChart
- Plot height default 190; top pad 10; x-label row 16 below the plot.
- Y: 0..niceMax(max(values, referenceY)), divisible into thirds. Gridlines at 0, ⅓, ⅔, max: baseline rgba(255,255,255,0.14) + 1px rgba(0,0,0,0.5) under; others rgba(255,255,255,0.05).
- Left gutter = max(24, longest label chars × 6 + 8); labels right-aligned 6px from the plot, mono --text-meta, --ink-dim.
- Plot inset 4px left and right so end dots don't clip.

Lines
- Halo: 3.5px rgba(0,0,0,0.55), then series stroke 1.5px. Same path, same dash.
- Joins: miter; fall back to bevel when the miter length exceeds 4 × half-width (≈29° turn or sharper). Caps butt.
- Estimated: dash 4 on / 3 off on both halo and stroke. Area fill for estimates at half strength.
- null breaks the run. A run with one point draws a 4px dot (r 2) with a 1px rgba(0,0,0,0.75) ring.

Area
- From the line down to the y=0 baseline. Vertical fade: series colour at 24% alpha at the plot top → 0% at the baseline (12% for estimated). Gradient spans the plot height, not the run's own bbox.

Dots
- `dots`: 5px (r 2.5) + 1px rgba(0,0,0,0.75) ring. Hidden when n > plotWidth / 4.
- Hovered: 7px (r 3.5) + 1px rgba(0,0,0,0.8) ring + 1px --ink-value outer ring at r 4.5.
- Current (running): r 3 fill --surface-app, 1.5px series-colour stroke, over a r 4.5 rgba(0,0,0,0.6) backing. Hover replaces it with the hovered dot.

Hover
- Snap to the nearest x (binary search on sorted x). Guide: 1px rgba(255,255,255,0.18), full plot height.
- Tooltip: BarChart chrome (--surface-tooltip, 1px rgba(0,0,0,0.7), 6×8 pad, 11px). Sits 10px right of the guide, or left when past the midline; top-aligned. Header --ink-max 500; "running" accent caption if current. Rows in reverse series order: 10×2 swatch (dashed if estimated), name, mono value right; "—" at 50% opacity for null.

X labels
- Index axis: every ceil(n / floor(plotW/64)) points, anchored on the newest.
- Time axis: finest of 1/3/6/12 h, 1/2 d, 1/2 wk (Mondays), 1/3/12 mo with span/unit ≤ floor(plotW/64). Midnight hour ticks show the date; January month ticks show the year.
- Current: "now" in --accent at the running x; drop other labels within 44px of it. Baseline tick under it: 12×2 --accent with a 4px --accent-glow.
- Labels within 28px of an edge left/right-align instead of centring.

Reference line: 1px dash (3 on / 2 off) --ink-value at 70%, full plot width; label mono caption right-aligned above it on a --surface-app backing.

Reduction: when n > 2 × plotWidth, keep per pixel column the min and max (in index order); a column containing a null ends the run after it. Vertex count ≤ 4 × plotWidth regardless of n.

Legend: as BarChart; swatch is a 14×2 line (+6px dot if `dots`). Hover fades other series to 25%. Extra entries: reference (dashed 12×1) and "current window · provisional" (hollow 6px ring).
