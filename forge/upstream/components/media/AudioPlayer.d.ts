import * as React from "react";

/** Bar audio player: play key, title + time, scrubber, mute + volume. Simulates `duration` when no src is given. */
export interface AudioPlayerProps {
  src?: string;
  /** Seconds. Used only without src (simulated playback for mocks). */
  duration?: number;
  title?: string;
  /** Secondary text after the title, e.g. format or artist. */
  meta?: string;
  /** Single 28px row without the title line. */
  compact?: boolean;
  loop?: boolean;
  /** Show the mute + volume control. Default true. */
  volume?: boolean;
}

export declare function AudioPlayer(props: AudioPlayerProps): React.JSX.Element;
