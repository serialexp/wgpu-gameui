Calibration scatter in a well. Flag readings excluded from the fit.

```jsx
<ScatterPlot points={readings.map(r => ({ x: r.t, y: r.ratio, flagged: r.noLocal, tip: r.when }))}
  reference_y={median} format={v => v.toFixed(0) + " tok/pt"} xLabels={["14 d ago", "now"]} />
```

Under `minPoints` (3) it shows the empty state with the count so far.
