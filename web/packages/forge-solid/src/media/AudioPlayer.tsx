// Port of components/media/AudioPlayer.jsx (Forge DS snapshot 1797569150-6948).
//
// Bar player: play key · title + time over the scrubber · mute + volume. Without src it simulates
// `duration`. compact = one 28px row (no title line), for inline use in panels and list rows.

import { type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Icon } from "../keys/Icon.tsx";
import { IconKey } from "../keys/IconKey.tsx";
import { PlayButton } from "./PlayButton.tsx";
import { Scrubber } from "./Scrubber.tsx";
import { fmtTime, useMedia } from "./useMedia.ts";

/** The speaker glyph for a volume (0–1), crossed out when muted or silent. */
export function VolGlyph(props: { v: number; muted?: boolean }): JSX.Element {
  const name = () => (props.muted || props.v === 0 ? "speaker-x" : props.v < 0.5 ? "speaker-low" : "speaker-high");
  return <Icon name={name()} size="var(--icon-key-sm)" />;
}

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

/** A volume scrubber's readout. */
export const percent = (v: number): string => `${Math.round(v * 100)}%`;

export function AudioPlayer(rawProps: AudioPlayerProps): JSX.Element {
  const props = mergeProps({ duration: 0, compact: false, loop: false, volume: true }, rawProps);
  const [ref, m, api] = useMedia(props);
  const vol = () => (m.muted ? 0 : m.volume);
  const failed = () => m.state === "error";
  const time = () => (
    <span
      style={sx({
        font: "10.5px var(--font-mono)",
        color: "var(--ink-glyph)",
        whiteSpace: "nowrap",
        fontVariantNumeric: "tabular-nums",
      })}
    >
      {fmtTime(m.time)}
      <span style={sx({ color: "var(--ink-dim)" })}> / {fmtTime(m.duration)}</span>
    </span>
  );
  const seek = () => (
    <Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} disabled={failed()} />
  );
  return (
    <div
      style={sx({
        display: "flex",
        alignItems: "center",
        gap: "10px",
        padding: props.compact ? "0 8px" : "8px 10px",
        minHeight: props.compact ? "28px" : undefined,
        boxSizing: "border-box",
        minWidth: 0,
        background: "var(--surface-toolbar)",
        border: "1px solid var(--edge-hard)",
        borderRadius: "var(--radius)",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 1px 2px rgba(0,0,0,0.45)",
      })}
    >
      <Show when={props.src}>
        <audio ref={ref} src={props.src} preload="metadata" loop={props.loop} />
      </Show>
      <PlayButton state={m.state} size={props.compact ? 20 : 28} onClick={api.toggle} />
      <Show
        when={props.compact}
        fallback={
          <div style={sx({ display: "flex", flexDirection: "column", flex: 1, minWidth: 0 })}>
            <div style={sx({ display: "flex", alignItems: "baseline", gap: "8px", minWidth: 0 })}>
              <span
                data-audio-title=""
                style={sx({
                  flex: 1,
                  minWidth: 0,
                  font: "500 11.5px var(--font-sans)",
                  color: failed() ? "var(--danger-rule)" : "var(--ink-title)",
                  textShadow: "var(--carve)",
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                })}
              >
                {failed() ? "Can’t play this file" : props.title || "Untitled"}
                <Show when={props.meta && !failed()}>
                  <span style={sx({ color: "var(--ink-muted)", fontWeight: 400 })}> · {props.meta}</span>
                </Show>
              </span>
              {time()}
            </div>
            <div style={sx({ display: "flex", alignItems: "center", height: "12px", marginTop: "4px" })}>{seek()}</div>
          </div>
        }
      >
        {time()}
        {seek()}
      </Show>
      <Show when={props.volume}>
        <div style={sx({ display: "flex", alignItems: "center", gap: "4px", flex: "none" })}>
          <IconKey
            glyph={<VolGlyph v={vol()} muted={m.muted} />}
            size={22}
            tone="ghost"
            title={m.muted ? "Unmute" : "Mute"}
            onClick={api.toggleMute}
          />
          <div style={sx({ width: "56px", display: "flex" })}>
            <Scrubber value={vol()} max={1} step={0.05} onSeek={api.setVolume} format={percent} label="Volume" />
          </div>
        </div>
      </Show>
    </div>
  );
}
