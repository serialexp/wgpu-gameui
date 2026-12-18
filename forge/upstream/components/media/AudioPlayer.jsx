import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { IconKey } from "../keys/IconKey.jsx";
import { PlayButton } from "./PlayButton.jsx";
import { Scrubber } from "./Scrubber.jsx";
import { useMedia, fmtTime } from "./useMedia.js";

export const VolGlyph = ({ v, muted }) => <Icon name={muted || v === 0 ? "speaker-x" : v < 0.5 ? "speaker-low" : "speaker-high"} size="var(--icon-key-sm)" />;

// Bar player: play key · title + time over the scrubber · mute + volume. Without src it simulates `duration`.
// compact = one 28px row (no title line), for inline use in panels and list rows.
export function AudioPlayer({ src, duration = 0, title, meta, compact = false, loop = false, volume: showVol = true }) {
  const [ref, m, api] = useMedia({ src, duration, loop });
  const vol = m.muted ? 0 : m.volume;
  const time = <span style={{ font: "10.5px var(--font-mono)", color: "var(--ink-glyph)", whiteSpace: "nowrap", fontVariantNumeric: "tabular-nums" }}>{fmtTime(m.time)}<span style={{ color: "var(--ink-dim)" }}> / {fmtTime(m.duration)}</span></span>;
  const volume = showVol ? <div style={{ display: "flex", alignItems: "center", gap: "4px", flex: "none" }}>
    <IconKey glyph={<VolGlyph v={vol} muted={m.muted} />} size={22} tone="ghost" title={m.muted ? "Unmute" : "Mute"} onClick={api.toggleMute} />
    <div style={{ width: "56px", display: "flex" }}><Scrubber value={vol} max={1} step={0.05} onSeek={api.setVolume} format={v => Math.round(v * 100) + "%"} label="Volume" /></div>
  </div> : null;
  return (
    <div style={{ display: "flex", alignItems: "center", gap: "10px", padding: compact ? "0 8px" : "8px 10px", minHeight: compact ? "28px" : undefined, boxSizing: "border-box", minWidth: 0,
      background: "var(--surface-toolbar)", border: "1px solid var(--edge-hard)", borderRadius: "var(--radius)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 1px 2px rgba(0,0,0,0.45)" }}>
      {src ? <audio ref={ref} src={src} preload="metadata" loop={loop}></audio> : null}
      <PlayButton state={m.state} size={compact ? 20 : 28} onClick={api.toggle} />
      {compact ? <>{time}<Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} disabled={m.state === "error"} /></>
        : <div style={{ display: "flex", flexDirection: "column", flex: 1, minWidth: 0 }}>
          <div style={{ display: "flex", alignItems: "baseline", gap: "8px", minWidth: 0 }}>
            <span style={{ flex: 1, minWidth: 0, font: "500 11.5px var(--font-sans)", color: m.state === "error" ? "var(--danger-rule)" : "var(--ink-title)", textShadow: "var(--carve)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
              {m.state === "error" ? "Can’t play this file" : title || "Untitled"}{meta && m.state !== "error" ? <span style={{ color: "var(--ink-muted)", fontWeight: 400 }}> · {meta}</span> : null}
            </span>
            {time}
          </div>
          <div style={{ display: "flex", alignItems: "center", height: "12px", marginTop: "4px" }}><Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} disabled={m.state === "error"} /></div>
        </div>}
      {volume}
    </div>
  );
}
