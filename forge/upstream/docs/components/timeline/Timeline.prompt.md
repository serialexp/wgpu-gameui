# Timeline

Keyframe dope sheet for a bottom dock — cutscenes, sprite animation, door/light sequences. Put it inside a DockPanel.

```jsx
<DockPanel tabs={["Timeline", "Console"]} value="Timeline" height={260}>
  <Timeline tracks={tracks} onChange={setTracks} length={240} fps={24} range={range} onRange={setRange} markers={[{ t: 48, label: "door opens" }]} />
</DockPanel>
```

- Tracks are a flat list. `depth` indents; a `group` row collapses everything deeper under it and, without its own `keys`, shows a small-diamond summary of its children's keys. Clicking a summary key selects the child keys at that frame.
- Key shape shows interpolation: diamond = ease, circle = linear, square = hold. A hold draws a bar to the next key.
- Mouse: click/drag the ruler to scrub. Click a key to select (Shift/Ctrl toggles); drag to move all selected keys, snapped to whole frames and clamped to 0…length. Drag empty lane space to marquee-select. Double-click a lane to add a key. Ctrl/⌘ + wheel zooms around the pointer.
- Keys (timeline focused): ← → step 1 frame (Shift = 10) · Home / End jump to range in/out · , / . previous/next key · Space play/pause · Delete removes selected keys · Ctrl/⌘ A selects all · = / − zoom · Esc clears selection.
- Hover a track label to reveal M (mute) and L (lock). Locked tracks' keys can be selected but not edited. Muted tracks' keys fade.
- `range` shades frames outside it and playback loops inside it when Loop is latched. Pass `onRange` to make the ends draggable.
- Markers (pass `onMarkers` to edit): M or "+ Marker" adds one at the playhead and opens its name field — or renames the one already there. Drag a flag to move it (snaps to frames, never scrubs). Click a flag to select it and jump the playhead there. Double-click renames. Delete removes the selected marker when no keys are selected. Flags and their dashed lines sit at cell centres, like keys.
- Markers are amber: they are notes, not state. The playhead and selection are the only accent.
- The timeline owns zoom, selection, collapse and (unless controlled) frame and playing. Track data is always controlled — wire `onChange`.
- Each frame is a cell. Grid lines sit on cell edges (stronger at labelled frames; per-step instead of per-frame below 3 px/frame) and run the full lane height; keys sit at cell centres. The current frame lights its whole column, ruler included — a solid accent line when zoomed below 4 px/frame. Ranges are inclusive cells.
- Don't use it for curve editing; it shows timing only.
