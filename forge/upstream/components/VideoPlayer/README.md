Video frame with a toolbar strip underneath: scrubber, play, mute + volume, time, speed, fullscreen. The controls are always visible.

```jsx
<VideoPlayer src="capture_0412.mp4" title="capture_0412.mp4" />
<VideoPlayer duration={42} poster={thumbUrl} />   // no src: simulated playback for mocks
```

Click the frame to play/pause; double-click for fullscreen. When the player has focus: Space/K play · ←/→ 5 s · M mute · F fullscreen. The speed key cycles 0.5×, 1×, 1.5×, 2×.
