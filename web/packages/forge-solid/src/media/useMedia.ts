// Port of components/media/useMedia.js (Forge DS snapshot 1797569150-6948).
//
// One media clock for every player. With src it mirrors a real <audio>/<video> (attach the
// ref); without src it simulates playback of `duration` seconds so mocks and cards still run —
// including a download that fills ~3 s/s ahead of the playhead and stalls playback (state
// "loading") if the playhead catches it.
//
// The clock is a store, so a `timeupdate` writes `time` (and `buffered`) and only what reads
// them repaints: the time text and the scrubber's fill and knob, not the player.

import { type Accessor, createEffect, createMemo, createSignal, onCleanup } from "solid-js";
import { createStore } from "solid-js/store";

export type MediaState = "paused" | "playing" | "loading" | "ended" | "error";

export interface MediaClock {
  readonly playing: boolean;
  readonly time: number;
  readonly duration: number;
  readonly buffered: number;
  readonly loading: boolean;
  readonly ended: boolean;
  readonly error: boolean;
  readonly volume: number;
  readonly muted: boolean;
  readonly rate: number;
  /** error · loading (while playing) · ended · playing · paused. */
  readonly state: MediaState;
}

export interface MediaApi {
  toggle(): void;
  seek(t: number): void;
  setVolume(v: number): void;
  toggleMute(): void;
  setRate(r: number): void;
}

/** What the clock follows; read reactively (pass a component's props). */
export interface MediaOptions {
  readonly src?: string;
  readonly duration?: number;
  readonly loop?: boolean;
}

const SYNC_EVENTS = [
  "timeupdate",
  "play",
  "pause",
  "durationchange",
  "progress",
  "ended",
  "volumechange",
  "ratechange",
  "loadedmetadata",
];
const READY_EVENTS = ["canplay", "playing", "loadeddata"];

/** `[ref, clock, api]`: hand `ref` to the <audio>/<video> element when there is a src. */
export function useMedia(opts: MediaOptions): [(el: HTMLMediaElement) => void, MediaClock, MediaApi] {
  const [el, setEl] = createSignal<HTMLMediaElement>();
  const duration0 = opts.duration ?? 0;
  const [s, setS] = createStore<{ -readonly [K in keyof MediaClock]: MediaClock[K] }>({
    playing: false,
    time: 0,
    duration: opts.src ? 0 : duration0,
    buffered: opts.src ? 0 : duration0 * 0.15,
    loading: false,
    ended: false,
    error: false,
    volume: 1,
    muted: false,
    rate: 1,
    get state(): MediaState {
      return this.error
        ? "error"
        : this.loading && this.playing
          ? "loading"
          : this.ended
            ? "ended"
            : this.playing
              ? "playing"
              : "paused";
    },
  });

  // Mirror the element (src), or reset the simulation's clip (no src).
  createEffect(() => {
    const src = opts.src;
    const duration = opts.duration ?? 0;
    const m = el();
    if (!src) {
      setS({ duration, buffered: duration * 0.15, error: false, loading: false });
      return;
    }
    if (!m) return;
    const sync = () =>
      setS({
        playing: !m.paused,
        time: m.currentTime,
        duration: Number.isFinite(m.duration) ? m.duration : 0,
        buffered: m.buffered.length ? m.buffered.end(m.buffered.length - 1) : 0,
        ended: m.ended,
        volume: m.volume,
        muted: m.muted,
        rate: m.playbackRate,
      });
    const wait = () => setS("loading", true);
    const ready = () => setS({ loading: false, error: false });
    const fail = () => setS({ error: true, loading: false, playing: false });
    for (const e of SYNC_EVENTS) m.addEventListener(e, sync);
    for (const e of READY_EVENTS) m.addEventListener(e, ready);
    m.addEventListener("waiting", wait);
    m.addEventListener("error", fail);
    onCleanup(() => {
      for (const e of SYNC_EVENTS) m.removeEventListener(e, sync);
      for (const e of READY_EVENTS) m.removeEventListener(e, ready);
      m.removeEventListener("waiting", wait);
      m.removeEventListener("error", fail);
    });
  });

  // The simulated playhead: one step a frame while playing without src.
  createEffect(() => {
    if (opts.src || !s.playing) return;
    let last = performance.now();
    let raf = 0;
    const tick = (t: number) => {
      const dt = (t - last) / 1000;
      last = t;
      let n = s.time + dt * s.rate;
      if (s.buffered < s.duration && n >= s.buffered) setS({ time: s.buffered, loading: true });
      else if (n >= s.duration && !opts.loop) {
        setS({ time: s.duration, playing: false, ended: true, loading: false });
        return;
      } else {
        if (n >= s.duration) n = 0;
        setS({ time: n, loading: false });
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    onCleanup(() => cancelAnimationFrame(raf));
  });

  // The simulated download, 0.3 s every 100 ms. Deviation: the interval stops once the clip is
  // all buffered (upstream's keeps firing, writing nothing, for the player's life).
  const filling: Accessor<boolean> = createMemo(() => !opts.src && s.buffered < s.duration);
  createEffect(() => {
    if (!filling()) return;
    const i = setInterval(() => setS("buffered", Math.min(s.duration, s.buffered + 0.3)), 100);
    onCleanup(() => clearInterval(i));
  });

  const media = () => (opts.src ? el() : undefined);
  const api: MediaApi = {
    toggle() {
      const m = media();
      if (m) {
        if (m.paused) {
          if (m.ended) m.currentTime = 0;
          m.play()?.catch(() => {});
        } else m.pause();
        return;
      }
      if (!opts.src) {
        if (s.playing) setS("playing", false);
        else setS({ playing: true, ended: false, time: s.ended ? 0 : s.time });
      }
    },
    seek(t) {
      const m = media();
      const v = Math.max(0, Math.min(t, s.duration || t));
      if (m) m.currentTime = v;
      setS({ time: v, ended: false, buffered: opts.src ? s.buffered : Math.max(s.buffered, v) });
    },
    setVolume(v) {
      const m = media();
      if (m) {
        m.volume = v;
        m.muted = v === 0;
      }
      setS({ volume: v, muted: v === 0 });
    },
    toggleMute() {
      const m = media();
      const mu = !s.muted;
      if (m) {
        m.muted = mu;
        if (!mu && m.volume === 0) m.volume = 0.5;
      }
      setS({ muted: mu, volume: !mu && s.volume === 0 ? 0.5 : s.volume });
    },
    setRate(r) {
      const m = media();
      if (m) m.playbackRate = r;
      setS("rate", r);
    },
  };
  return [setEl, s, api];
}

/** `m:ss`, or `h:mm:ss` from an hour; anything not a finite non-negative number is 0:00. */
export function fmtTime(t: number): string {
  const v = !Number.isFinite(t) || t < 0 ? 0 : t;
  const h = Math.floor(v / 3600);
  const m = Math.floor(v / 60) % 60;
  const sec = Math.floor(v % 60);
  return `${h ? `${h}:${String(m).padStart(2, "0")}` : m}:${String(sec).padStart(2, "0")}`;
}
