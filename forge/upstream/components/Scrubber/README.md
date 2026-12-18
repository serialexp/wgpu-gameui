Media timeline track: a dim buffered layer with the played accent fill on top. The knob is always visible, and a tooltip shows the time under the pointer.

```jsx
<Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} />
<Scrubber value={vol} max={1} onSeek={setVol} format={v => Math.round(v * 100) + "%"} label="Volume" />
```

Arrow keys step 5 s (Shift for 30 s); Home/End jump to the ends.
