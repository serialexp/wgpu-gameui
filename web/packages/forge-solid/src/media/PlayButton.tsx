// Port of components/media/PlayButton.jsx (Forge DS snapshot 1797569150-6948).
//
// Play/pause key. Playing = latched (held, accent face) so state reads at a glance even without
// the glyph. loading keeps the latch and swaps in a spinner · ended shows replay · error is a
// dead key with a red "!". progress (0–1, optional) draws a 2px accent strip along the bottom
// of the face — for sample previews in lists.

import { type JSX, Match, mergeProps, Show, Switch } from "solid-js";
import { Spinner } from "../feedback/Spinner.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";
import type { MediaState } from "./useMedia.ts";

/** Play/pause key that shows playback state: latched while playing, spinner while buffering, replay when ended, red "!" on error. */
export interface PlayButtonProps {
  state?: MediaState;
  onClick?: () => void;
  /** Square size in px. 24 toolbar · 18 inline row · 32+ player hero. */
  size?: number;
  /** 0–1. Optional 2px progress strip along the bottom of the face. */
  progress?: number;
  title?: string;
  disabled?: boolean;
}

const FACE: SxStyle = { position: "relative", overflow: "hidden" };
const FACE_ERROR: SxStyle = { ...FACE, color: "var(--danger-rule)", cursor: "default" };

export function PlayButton(rawProps: PlayButtonProps): JSX.Element {
  const props = mergeProps({ state: "paused" as MediaState, size: 24 }, rawProps);
  const px = () => Math.round(props.size * 0.42);
  const playing = () => props.state === "playing" || props.state === "loading";
  const err = () => props.state === "error";
  const label = () =>
    props.title || (err() ? "Can’t play" : playing() ? "Pause" : props.state === "ended" ? "Replay" : "Play");
  // A dead key on error: the handler asks at press time.
  const click = () => {
    if (!err()) props.onClick?.();
  };
  const glyph = () => (playing() ? "pause" : props.state === "ended" ? "replay" : "play");
  const face = () => (err() ? FACE_ERROR : FACE);
  // Key's handlers read this: a plain function, so a read at press time builds no memo.
  const focusable = () => !err() && !props.disabled;
  const strip = () =>
    sx({
      position: "absolute",
      left: 0,
      bottom: 0,
      height: "2px",
      width: `${Math.max(0, Math.min(1, props.progress as number)) * 100}%`,
      background: playing() ? "var(--ink-on-latch)" : "var(--accent-tick)",
      opacity: playing() ? 0.8 : 1,
    });
  return (
    <Key
      tone="latch"
      held={playing()}
      size={props.size}
      title={label()}
      disabled={props.disabled}
      onClick={click}
      focusable={focusable()}
      faceStyle={face()}
    >
      <Switch>
        <Match when={err()}>
          <Icon name="exclamation-mark" weight="bold" size={Math.round(props.size * 0.5)} />
        </Match>
        <Match when={props.state === "loading"}>
          <Spinner size={Math.round(props.size * 0.5)} />
        </Match>
        <Match when={true}>
          <span style={sx({ display: "flex" })}>
            <Icon
              name={glyph() === "replay" ? "arrow-counter-clockwise" : glyph()}
              weight={glyph() === "replay" ? "bold" : "fill"}
              size={Math.round(px() * 1.25)}
            />
          </span>
        </Match>
      </Switch>
      <Show when={props.progress != null && !err()}>
        <span
          aria-hidden="true"
          data-play-progress=""
          style={strip()}
        />
      </Show>
    </Key>
  );
}
