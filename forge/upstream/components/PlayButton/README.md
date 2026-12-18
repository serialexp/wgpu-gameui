Play/pause key that shows playback state. Playing is the latched (held) key, so it looks pressed in.

```jsx
<PlayButton state={playing ? "playing" : "paused"} onClick={toggle} />
<PlayButton state="loading" />          // buffering: stays latched, shows a spinner
<PlayButton state="ended" />            // replay glyph
<PlayButton state="error" />            // red "!", not clickable
<PlayButton size={18} progress={0.4} /> // sample preview in a list row
```

Pair it with `useMedia` (in `components/media/useMedia.js`). The `state` field from `useMedia` plugs straight into this prop.
