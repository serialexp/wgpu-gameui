import * as React from "react";

/** Play/pause key that shows playback state: latched while playing, spinner while buffering, replay when ended, red "!" on error. */
export interface PlayButtonProps {
  state?: "paused" | "playing" | "loading" | "ended" | "error";
  onClick?: () => void;
  /** Square size in px. 24 toolbar · 18 inline row · 32+ player hero. */
  size?: number;
  /** 0–1. Optional 2px progress strip along the bottom of the face. */
  progress?: number;
  title?: string;
  disabled?: boolean;
}

export declare function PlayButton(props: PlayButtonProps): React.JSX.Element;
