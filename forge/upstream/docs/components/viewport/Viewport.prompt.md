# Viewport overlays

Everything that floats over the 3D scene. All of it sits on `hudGlass` — dark, blurred, hard-edged — because the pixels behind are unknown.

- **HudBar / HudKey / HudSep / HudSelect** — corner and edge strips. Top-left: camera and shading (`HudSelect`). Bottom-centre: snapping (`HudSelect up` so sheets open upward). Toggles latch with `on`.
- **ViewGizmo** — top-right. Positive axes are filled lettered knobs (axis tints), negative are hollow rings that show `−X` on hover. Click to look along an axis, drag the disc to orbit, click the caption to toggle Persp/Ortho.
- **TransformGizmo** — at the selection pivot. W / E / R switch move / rotate / scale. Axis tints for handles; the hot handle turns `--accent-match` and the others fade while dragging. Move: arrows, plane squares (tinted with the third axis), white centre square for screen-plane move. Rotate: front halves of the rings are grabbable, back halves dim; outer white ring rotates about the view axis; a wedge shows the sweep. Scale: cube ends, filled centre for uniform. Axes pointing at the camera fade; edge-on planes hide. Values are totals since drag start, already snapped — apply to the state captured at `start`. Pair with TransformReadout while dragging.
- **TransformReadout** — only while a move/rotate/scale drag is live; place it at the cursor. Shows axis constraint chips, signed deltas, active snap and the key hints. Pass `typed` once the user starts typing a number.
- **SelectionMarquee** — accent box during a drag-select. Add (⇧) shows `+`, subtract (Ctrl) is dashed with `−`. `count` is live.
- **MeasureLine** — white dashed line, distance pill at the midpoint. Snapped ends are amber diamonds.
- **ViewportStats** — off by default; a View toggle shows it. `budget` turns a row amber when exceeded.

Rules
- Accent only for live state (latched keys, selection box, active snap). Axis tints only for axes.
- Keep corners for persistent controls; the centre belongs to the scene. Transient marks (readout, marquee, measure) never take pointer events.
- Overlays use `--z-overlay`; menus from HUD keys use `--z-sheet`.
