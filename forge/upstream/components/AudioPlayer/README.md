Bar audio player: a play key, the title with elapsed/total time, a scrubber, and mute + volume.

```jsx
<AudioPlayer src="footsteps_gravel.wav" title="footsteps_gravel.wav" meta="48 kHz · stereo" />
<AudioPlayer duration={94} title="Ambience loop" />    // no src: simulated playback for mocks
<AudioPlayer compact src={url} volume={false} />       // 28px inline row
```

If a file fails to load, the title turns red ("Can’t play this file") and the play key shows "!".
