// Shared profiler helpers: duration formatting, zone palette hashing, token resolution for canvas drawing.
export function fmtMs(ms) {
  const a = Math.abs(ms);
  if (a < 1e-3) return Math.round(ms * 1e6) + " ns";
  if (a < 1) return (ms * 1e3).toFixed(a < 0.01 ? 2 : a < 0.1 ? 1 : 0) + " µs";
  if (a < 1000) return ms.toFixed(a < 10 ? 2 : 1) + " ms";
  return (ms / 1000).toFixed(2) + " s";
}
export function zoneSlot(name) {
  let h = 2166136261;
  for (let i = 0; i < name.length; i++) { h ^= name.charCodeAt(i); h = Math.imul(h, 16777619); }
  return (h >>> 0) % 8;
}
export const frameTone = (v, budget) => v <= budget ? "var(--prof-frame-ok)" : v <= budget * 2 ? "var(--prof-frame-warn)" : "var(--prof-frame-bad)";
const NAMES = ["prof-zone-0", "prof-zone-1", "prof-zone-2", "prof-zone-3", "prof-zone-4", "prof-zone-5", "prof-zone-6", "prof-zone-7", "prof-zone-ink", "prof-zone-ink-dim",
  "prof-zone-merged", "prof-zone-wait", "prof-lane", "prof-lane-alt", "prof-lane-header", "prof-ruler", "prof-frame-line", "prof-grid", "prof-frame-ok", "prof-frame-warn",
  "prof-frame-bad", "accent", "accent-glow", "accent-wash", "ink-row", "ink-dim", "ink-caption", "ink-2", "ink-max", "font-sans", "font-mono"];
export function readTokens(el) {
  const cs = getComputedStyle(el), o = {};
  NAMES.forEach(n => { o[n.replace(/-([a-z0-9])/g, (_, c) => c.toUpperCase())] = cs.getPropertyValue("--" + n).trim(); });
  o.zones = [0, 1, 2, 3, 4, 5, 6, 7].map(i => o["profZone" + i]);
  return o;
}
export function niceStep(raw) {
  const e = Math.pow(10, Math.floor(Math.log10(raw))), f = raw / e;
  return (f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10) * e;
}
