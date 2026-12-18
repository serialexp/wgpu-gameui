ZoneTimeline — Tracy-style instrumented zone view (flame chart over time, one lane per thread).

- Feed flat zones with `depth`; same-depth zones must not overlap. Mark idle/vsync/lock waits with `wait: true` so they recede.
- Colours hash the zone name into `--prof-zone-0…7` (dark, low chroma, never the accent hue). Accent is reserved for selection, measure band and the FrameGraph range.
- Interactions are part of the spec: wheel = zoom at cursor, drag = pan, shift-drag = measure, click = select, double-click = fit zone, click ruler frame = fit frame, click lane header = collapse.
- Put details for the selected zone (self time, call count, source) in an Inspector or stats Table beside it, not in the canvas.
- wgpu-gameui: draw from the same rules — merge sub-2px runs, clip labels to the zone box, label "name  duration" when both fit.
