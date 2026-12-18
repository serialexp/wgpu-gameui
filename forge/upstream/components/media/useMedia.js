import React from "react";

// One media clock for every player. With src it mirrors a real <audio>/<video> (attach the ref);
// without src it simulates playback of `duration` seconds so mocks and cards still run — including a download that
// fills ~3 s/s ahead of the playhead and stalls playback (state "loading") if the playhead catches it.
export function useMedia({ src, duration = 0, loop = false } = {}) {
  const ref = React.useRef(null);
  const [s, setS] = React.useState({ playing: false, time: 0, duration: src ? 0 : duration, buffered: src ? 0 : duration * 0.15, loading: false, ended: false, error: false, volume: 1, muted: false, rate: 1 });
  React.useEffect(() => {
    const el = ref.current;
    if (!src) { setS(p => ({ ...p, duration, buffered: duration * 0.15, error: false, loading: false })); return; }
    if (!el) return;
    const sync = () => setS(p => ({ ...p, playing: !el.paused, time: el.currentTime, duration: isFinite(el.duration) ? el.duration : 0,
      buffered: el.buffered.length ? el.buffered.end(el.buffered.length - 1) : 0, ended: el.ended, volume: el.volume, muted: el.muted, rate: el.playbackRate }));
    const wait = () => setS(p => ({ ...p, loading: true }));
    const ready = () => setS(p => ({ ...p, loading: false, error: false }));
    const fail = () => setS(p => ({ ...p, error: true, loading: false, playing: false }));
    const evs = ["timeupdate", "play", "pause", "durationchange", "progress", "ended", "volumechange", "ratechange", "loadedmetadata"];
    evs.forEach(e => el.addEventListener(e, sync));
    el.addEventListener("waiting", wait); el.addEventListener("error", fail);
    ["canplay", "playing", "loadeddata"].forEach(e => el.addEventListener(e, ready));
    return () => { evs.forEach(e => el.removeEventListener(e, sync)); el.removeEventListener("waiting", wait); el.removeEventListener("error", fail); ["canplay", "playing", "loadeddata"].forEach(e => el.removeEventListener(e, ready)); };
  }, [src, duration]);
  React.useEffect(() => {
    if (src || !s.playing) return;
    let raf, last = performance.now();
    const tick = t => {
      const dt = (t - last) / 1000; last = t;
      setS(p => { let n = p.time + dt * p.rate; if (p.buffered < p.duration && n >= p.buffered) return { ...p, time: p.buffered, loading: true }; if (n >= p.duration) { if (loop) n = 0; else return { ...p, time: p.duration, playing: false, ended: true, loading: false }; } return { ...p, time: n, loading: false }; });
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [src, s.playing, loop]);
  React.useEffect(() => {
    if (src) return;
    const i = setInterval(() => setS(p => p.buffered >= p.duration ? p : { ...p, buffered: Math.min(p.duration, p.buffered + 0.3) }), 100);
    return () => clearInterval(i);
  }, [src, duration]);
  const el = () => (src ? ref.current : null);
  const api = {
    toggle() {
      const m = el();
      if (m) { if (m.paused) { if (m.ended) m.currentTime = 0; const p = m.play(); p && p.catch(() => {}); } else m.pause(); return; }
      if (!src) setS(p => p.playing ? { ...p, playing: false } : { ...p, playing: true, ended: false, time: p.ended ? 0 : p.time });
    },
    seek(t) { const m = el(); const v = Math.max(0, Math.min(t, s.duration || t)); if (m) m.currentTime = v; setS(p => ({ ...p, time: v, ended: false, buffered: src ? p.buffered : Math.max(p.buffered, v) })); },
    setVolume(v) { const m = el(); if (m) { m.volume = v; m.muted = v === 0; } setS(p => ({ ...p, volume: v, muted: v === 0 })); },
    toggleMute() { const m = el(); const mu = !s.muted; if (m) { m.muted = mu; if (!mu && m.volume === 0) m.volume = 0.5; } setS(p => ({ ...p, muted: mu, volume: !mu && p.volume === 0 ? 0.5 : p.volume })); },
    setRate(r) { const m = el(); if (m) m.playbackRate = r; setS(p => ({ ...p, rate: r })); },
  };
  const state = s.error ? "error" : s.loading && s.playing ? "loading" : s.ended ? "ended" : s.playing ? "playing" : "paused";
  return [ref, { ...s, state }, api];
}

export const fmtTime = t => {
  if (!isFinite(t) || t < 0) t = 0;
  const h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60, sec = Math.floor(t % 60);
  return (h ? h + ":" + String(m).padStart(2, "0") : m) + ":" + String(sec).padStart(2, "0");
};
