import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { IconKey } from "../keys/IconKey.jsx";
import { PlayButton } from "./PlayButton.jsx";
import { Scrubber } from "./Scrubber.jsx";
import { VolGlyph } from "./AudioPlayer.jsx";
import { useMedia, fmtTime } from "./useMedia.js";
import { useFocusRing, ringStyle } from "../layout/focus.js";

const RATES = [0.5, 1, 1.5, 2];

// Video frame with a toolbar strip underneath. Controls never hide (Forge doesn't auto-hide UI).
// Click the frame to toggle; double-click for fullscreen. Keys (player focused): Space/K play · ←/→ 5 s · M mute · F fullscreen.
// Without src it simulates `duration` over a striped placeholder frame (or `poster`).
export function VideoPlayer({ src, poster, duration = 0, aspect = "16 / 9", loop = false, title }) {
  const [ref, m, api] = useMedia({ src, duration, loop });
  const box = React.useRef(null);
  const [fs, setFs] = React.useState(false);
  const [ring, fp] = useFocusRing();
  React.useEffect(() => { const f = () => setFs(document.fullscreenElement === box.current); document.addEventListener("fullscreenchange", f); return () => document.removeEventListener("fullscreenchange", f); }, []);
  const toggleFs = () => { if (document.fullscreenElement) document.exitFullscreen(); else box.current && box.current.requestFullscreen && box.current.requestFullscreen().catch(() => {}); };
  const key = e => {
    const k = e.key.toLowerCase();
    if (k === " " || k === "k") api.toggle(); else if (k === "arrowright") api.seek(m.time + 5); else if (k === "arrowleft") api.seek(m.time - 5);
    else if (k === "m") api.toggleMute(); else if (k === "f") toggleFs(); else return;
    e.preventDefault();
  };
  const vol = m.muted ? 0 : m.volume;
  const rate = () => api.setRate(RATES[(RATES.indexOf(m.rate) + 1) % RATES.length]);
  return (
    <div ref={box} tabIndex={0} onKeyDown={key} {...fp}
      style={{ display: "flex", flexDirection: "column", width: "100%", height: fs ? "100%" : undefined, overflow: "hidden", borderRadius: fs ? 0 : "var(--radius)", background: "var(--surface-toolbar)",
        border: fs ? "none" : "1px solid var(--edge-hard)", boxShadow: "0 1px 3px rgba(0,0,0,0.6)", userSelect: "none", outline: "none", ...ringStyle(ring) }}>
      <div style={{ position: "relative", flex: fs ? 1 : "none", aspectRatio: fs ? undefined : aspect, background: "#000", overflow: "hidden" }}>
      <div onClick={api.toggle} onDoubleClick={toggleFs} style={{ position: "absolute", inset: 0 }}>
        {src ? <video ref={ref} src={src} poster={poster} loop={loop} playsInline preload="metadata" style={{ width: "100%", height: "100%", objectFit: "contain", display: "block" }}></video>
          : poster ? <img src={poster} alt="" draggable={false} style={{ width: "100%", height: "100%", objectFit: "cover", display: "block" }} />
          : <div style={{ position: "absolute", inset: 0, background: "repeating-linear-gradient(135deg, rgba(255,255,255,0.035) 0 1px, transparent 1px 9px), var(--well-deep)", display: "flex", alignItems: "center", justifyContent: "center" }}>
            <span style={{ font: "11px var(--font-mono)", letterSpacing: "0.12em", color: "var(--ink-dim)" }}>{fmtTime(m.time)}</span>
          </div>}
      </div>
      {m.state === "error" ? <div style={{ position: "absolute", inset: 0, display: "flex", alignItems: "center", justifyContent: "center", background: "rgba(0,0,0,0.6)", pointerEvents: "none" }}>
        <span style={{ font: "500 11.5px var(--font-sans)", color: "var(--danger-rule)" }}>Can’t play this video</span></div> : null}
      {title ? <div style={{ position: "absolute", left: 0, right: 0, top: 0, padding: "8px 10px 18px", background: "linear-gradient(180deg, rgba(0,0,0,0.65), transparent)", font: "500 11.5px var(--font-sans)", color: "var(--ink-title)", textShadow: "var(--carve)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", pointerEvents: "none" }}>{title}</div> : null}
      </div>
      <div style={{ padding: "6px 10px 6px", borderTop: "1px solid var(--edge-hard)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06)", display: "flex", flexDirection: "column" }}>
        <div style={{ display: "flex", alignItems: "center", height: "12px", margin: "2px 2px 8px" }}><Scrubber value={m.time} max={m.duration} buffered={m.buffered} onSeek={api.seek} disabled={m.state === "error"} /></div>
        <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
          <PlayButton state={m.state} size={24} onClick={api.toggle} />
          <IconKey glyph={<VolGlyph v={vol} muted={m.muted} />} size={24} tone="ghost" title={m.muted ? "Unmute (M)" : "Mute (M)"} onClick={api.toggleMute} />
          <div style={{ width: "64px", display: "flex" }}><Scrubber value={vol} max={1} step={0.05} onSeek={api.setVolume} format={v => Math.round(v * 100) + "%"} label="Volume" /></div>
          <span style={{ marginLeft: "4px", font: "10.5px var(--font-mono)", color: "var(--ink-cell)", whiteSpace: "nowrap", fontVariantNumeric: "tabular-nums" }}>{fmtTime(m.time)}<span style={{ color: "var(--ink-glyph)" }}> / {fmtTime(m.duration)}</span></span>
          <span style={{ flex: 1 }}></span>
          <Key tone="ghost" mono fontSize={10} pad="0 6px" faceStyle={{ height: "24px", minWidth: "34px" }} title="Playback speed" onClick={rate}>{m.rate + "×"}</Key>
          <IconKey glyph={fs ? "corners-in" : "corners-out"} size={24} tone={fs ? "latch" : "ghost"} held={fs} title={fs ? "Exit full screen (F)" : "Full screen (F)"} onClick={toggleFs} />
        </div>
      </div>
    </div>
  );
}
