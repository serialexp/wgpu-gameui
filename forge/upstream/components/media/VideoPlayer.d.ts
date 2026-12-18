import * as React from "react";

/** Video frame with a toolbar strip beneath: scrubber, play, mute + volume, time, speed, fullscreen. Controls are always visible. */
export interface VideoPlayerProps {
  src?: string;
  poster?: string;
  /** Seconds. Used only without src (simulated playback over a placeholder frame). */
  duration?: number;
  /** CSS aspect-ratio. Default "16 / 9". */
  aspect?: string;
  loop?: boolean;
  /** Shown in a top scrim over the frame. */
  title?: string;
}

export declare function VideoPlayer(props: VideoPlayerProps): React.JSX.Element;
