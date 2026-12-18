// Port of components/media/VideoPlayer.jsx (Forge DS snapshot 1797569150-6948).
//
// Video frame with a toolbar strip underneath. Controls never hide (Forge doesn't auto-hide UI).
// Click the frame to toggle; double-click for fullscreen. Keys (player focused): Space/K play ·
// ←/→ 5 s · M mute · F fullscreen. Without src it simulates `duration` over a striped
// placeholder frame (or `poster`).

import { createSignal, type JSX, Match, mergeProps, onCleanup, onMount, Show, Switch } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { IconKey } from "../keys/IconKey.tsx";
import { Key } from "../keys/Key.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { percent, VolGlyph } from "./AudioPlayer.tsx";
import { PlayButton } from "./PlayButton.tsx";
import { Scrubber } from "./Scrubber.tsx";
import { fmtTime, useMedia } from "./useMedia.ts";

const RATES = [0.5, 1, 1.5, 2];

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

export function VideoPlayer(rawProps: VideoPlayerProps): JSX.Element {
  const props = mergeProps({ duration: 0, aspect: "16 / 9", loop: false }, rawProps);
  const [ref, m, api] = useMedia(props);
  let box: HTMLDivElement | undefined;
  const [fs, setFs] = createSignal(false);
  const [ring, fp] = useFocusRing();
  onMount(() => {
    const f = () => setFs(document.fullscreenElement === box);
    document.addEventListener("fullscreenchange", f);
    onCleanup(() => document.removeEventListener("fullscreenchange", f));
  });
  const toggleFs = () => {
    if (document.fullscreenElement) document.exitFullscreen();
    else box?.requestFullscreen?.().catch(() => {});
  };
  const key = (e: KeyboardEvent) => {
    // Deviation: a key a control inside already took (it prevents the default) is not the
    // player's too. Upstream's player also acts on it: Space on the focused play key toggled
    // twice (the key's own press on keyup, the player's on keydown), and ←/→ on a focused
    // scrubber seeked twice.
    if (e.defaultPrevented) return;
    const k = e.key.toLowerCase();
    if (k === " " || k === "k") api.toggle();
    else if (k === "arrowright") api.seek(m.time + 5);
    else if (k === "arrowleft") api.seek(m.time - 5);
    else if (k === "m") api.toggleMute();
    else if (k === "f") toggleFs();
    else return;
    e.preventDefault();
  };
  const vol = () => (m.muted ? 0 : m.volume);
  const rate = () => api.setRate(RATES[(RATES.indexOf(m.rate) + 1) % RATES.length]);
  const failed = () => m.state === "error";
  return (
    <div
      ref={box}
      tabIndex={0}
      onKeyDown={key}
      onFocus={fp.onFocus}
      onBlur={fp.onBlur}
      style={sx(
        {
          display: "flex",
          flexDirection: "column",
          width: "100%",
          height: fs() ? "100%" : undefined,
          overflow: "hidden",
          borderRadius: fs() ? 0 : "var(--radius)",
          background: "var(--surface-toolbar)",
          border: fs() ? "none" : "1px solid var(--edge-hard)",
          boxShadow: "0 1px 3px rgba(0,0,0,0.6)",
          userSelect: "none",
          outline: "none",
        },
        ringStyle(ring()),
      )}
    >
      <div
        style={sx({
          position: "relative",
          flex: fs() ? 1 : "none",
          aspectRatio: fs() ? undefined : props.aspect,
          background: "#000",
          overflow: "hidden",
        })}
      >
        <div data-video-frame="" onClick={api.toggle} onDblClick={toggleFs} style={sx({ position: "absolute", inset: 0 })}>
          <Switch>
            <Match when={props.src}>
              <video
                ref={ref}
                src={props.src}
                poster={props.poster}
                loop={props.loop}
                playsinline
                preload="metadata"
                style={sx({ width: "100%", height: "100%", objectFit: "contain", display: "block" })}
              />
            </Match>
            <Match when={props.poster}>
              <img
                src={props.poster}
                alt=""
                draggable={false}
                style={sx({ width: "100%", height: "100%", objectFit: "cover", display: "block" })}
              />
            </Match>
            <Match when={true}>
              <div
                style={sx({
                  position: "absolute",
                  inset: 0,
                  background:
                    "repeating-linear-gradient(135deg, rgba(255,255,255,0.035) 0 1px, transparent 1px 9px), var(--well-deep)",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                })}
              >
                <span style={sx({ font: "11px var(--font-mono)", letterSpacing: "0.12em", color: "var(--ink-dim)" })}>
                  {fmtTime(m.time)}
                </span>
              </div>
            </Match>
          </Switch>
        </div>
        <Show when={failed()}>
          <div
            style={sx({
              position: "absolute",
              inset: 0,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              background: "rgba(0,0,0,0.6)",
              pointerEvents: "none",
            })}
          >
            <span style={sx({ font: "500 11.5px var(--font-sans)", color: "var(--danger-rule)" })}>
              Can’t play this video
            </span>
          </div>
        </Show>
        <Show when={props.title}>
          <div
            style={sx({
              position: "absolute",
              left: 0,
              right: 0,
              top: 0,
              padding: "8px 10px 18px",
              background: "linear-gradient(180deg, rgba(0,0,0,0.65), transparent)",
              font: "500 11.5px var(--font-sans)",
              color: "var(--ink-title)",
              textShadow: "var(--carve)",
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
              pointerEvents: "none",
            })}
          >
            {props.title}
          </div>
        </Show>
      </div>
      <div
        style={sx({
          padding: "6px 10px 6px",
          borderTop: "1px solid var(--edge-hard)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06)",
          display: "flex",
          flexDirection: "column",
        })}
      >
        <div style={sx({ display: "flex", alignItems: "center", height: "12px", margin: "2px 2px 8px" })}>
          <Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} disabled={failed()} />
        </div>
        <div style={sx({ display: "flex", alignItems: "center", gap: "6px" })}>
          <PlayButton state={m.state} size={24} onClick={api.toggle} />
          <IconKey
            glyph={<VolGlyph v={vol()} muted={m.muted} />}
            size={24}
            tone="ghost"
            title={m.muted ? "Unmute (M)" : "Mute (M)"}
            onClick={api.toggleMute}
          />
          <div style={sx({ width: "64px", display: "flex" })}>
            <Scrubber value={vol()} max={1} step={0.05} onSeek={api.setVolume} format={percent} label="Volume" />
          </div>
          <span
            data-video-time=""
            style={sx({
              marginLeft: "4px",
              font: "10.5px var(--font-mono)",
              color: "var(--ink-cell)",
              whiteSpace: "nowrap",
              fontVariantNumeric: "tabular-nums",
            })}
          >
            {fmtTime(m.time)}
            <span style={sx({ color: "var(--ink-glyph)" })}> / {fmtTime(m.duration)}</span>
          </span>
          <span style={sx({ flex: 1 })} />
          <Key
            tone="ghost"
            mono
            fontSize={10}
            pad="0 6px"
            faceStyle={RATE_FACE}
            title="Playback speed"
            onClick={rate}
          >
            {`${m.rate}×`}
          </Key>
          <IconKey
            glyph={fs() ? "corners-in" : "corners-out"}
            size={24}
            tone={fs() ? "latch" : "ghost"}
            held={fs()}
            title={fs() ? "Exit full screen (F)" : "Full screen (F)"}
            onClick={toggleFs}
          />
        </div>
      </div>
    </div>
  );
}

const RATE_FACE = { height: "24px", minWidth: "34px" };
