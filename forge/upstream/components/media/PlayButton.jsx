import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { Spinner } from "../feedback/Spinner.jsx";

const Glyph = ({ kind, px }) => <Icon name={kind === "replay" ? "arrow-counter-clockwise" : kind} weight={kind === "replay" ? "bold" : "fill"} size={Math.round(px * 1.25)} />;

// Play/pause key. Playing = latched (held, accent face) so state reads at a glance even without the glyph.
// loading keeps the latch and swaps in a spinner · ended shows replay · error is a dead key with a red "!".
// progress (0–1, optional) draws a 2px accent strip along the bottom of the face — for sample previews in lists.
export function PlayButton({ state = "paused", onClick, size = 24, progress, title, disabled }) {
  const px = Math.round(size * 0.42);
  const playing = state === "playing" || state === "loading";
  const err = state === "error";
  const label = title || (err ? "Can’t play" : playing ? "Pause" : state === "ended" ? "Replay" : "Play");
  return (
    <Key tone="latch" held={playing} size={size} title={label} disabled={disabled} onClick={err ? undefined : onClick} focusable={!err && !disabled}
      faceStyle={{ position: "relative", overflow: "hidden", ...(err ? { color: "var(--danger-rule)", cursor: "default" } : null) }}>
      {err ? <Icon name="exclamation-mark" weight="bold" size={Math.round(size * 0.5)} />
        : state === "loading" ? <Spinner size={Math.round(size * 0.5)} />
        : <span style={{ display: "flex" }}><Glyph kind={playing ? "pause" : state === "ended" ? "replay" : "play"} px={px} /></span>}
      {progress != null && !err ? <span aria-hidden="true" style={{ position: "absolute", left: 0, bottom: 0, height: "2px", width: Math.max(0, Math.min(1, progress)) * 100 + "%", background: playing ? "var(--ink-on-latch)" : "var(--accent-tick)", opacity: playing ? 0.8 : 1 }}></span> : null}
    </Key>
  );
}
