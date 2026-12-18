FrameGraph — the per-frame bar strip at the top of a profiler (Tracy's frame graph).

- Pair with ZoneTimeline: convert the timeline's ms view to fractional frame indices for `range`, and map `onRangeChange` back to `{ start: frames[a].start, end: frames[b-1].end }`.
- Tones: ok ≤ budget, warn ≤ 2× budget, bad beyond (`--prof-frame-*`). Don't recolour per series — the tone *is* the reading.
- Keep `height` 40–64 in an editor panel; 24–32 with `summary={false}` as a viewport HUD strip.
- wgpu-gameui: draw bars as quads at fixed 4px + 1px gap; history scrolls in whole frames.
