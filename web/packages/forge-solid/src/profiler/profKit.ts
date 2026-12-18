// Port of components/profiler/profKit.js (Forge DS snapshot 1797569150-6948).
//
// Shared profiler helpers: duration formatting, zone palette hashing, token resolution for canvas drawing.

export function fmtMs(ms: number): string {
  const a = Math.abs(ms);
  if (a < 1e-3) return `${Math.round(ms * 1e6)} ns`;
  if (a < 1) return `${(ms * 1e3).toFixed(a < 0.01 ? 2 : a < 0.1 ? 1 : 0)} µs`;
  if (a < 1000) return `${ms.toFixed(a < 10 ? 2 : 1)} ms`;
  return `${(ms / 1000).toFixed(2)} s`;
}

export function zoneSlot(name: string): number {
  let h = 2166136261;
  for (let i = 0; i < name.length; i++) {
    h ^= name.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return (h >>> 0) % 8;
}

export const frameTone = (v: number, budget: number): string =>
  v <= budget ? "var(--prof-frame-ok)" : v <= budget * 2 ? "var(--prof-frame-warn)" : "var(--prof-frame-bad)";

const NAMES = [
  "prof-zone-0",
  "prof-zone-1",
  "prof-zone-2",
  "prof-zone-3",
  "prof-zone-4",
  "prof-zone-5",
  "prof-zone-6",
  "prof-zone-7",
  "prof-zone-ink",
  "prof-zone-ink-dim",
  "prof-zone-merged",
  "prof-zone-wait",
  "prof-lane",
  "prof-lane-alt",
  "prof-lane-header",
  "prof-ruler",
  "prof-frame-line",
  "prof-grid",
  "prof-frame-ok",
  "prof-frame-warn",
  "prof-frame-bad",
  "accent",
  "accent-glow",
  "accent-wash",
  "ink-row",
  "ink-dim",
  "ink-caption",
  "ink-2",
  "ink-max",
  "font-sans",
  "font-mono",
] as const;

type Camel<S extends string> = S extends `${infer A}-${infer B}${infer C}` ? `${A}${Uppercase<B>}${Camel<C>}` : S;

/** The profiler's tokens as computed at an element, camelCased (`--prof-zone-ink` → `profZoneInk`), plus `zones`. */
export type ProfTokens = { [K in (typeof NAMES)[number] as Camel<K>]: string } & { zones: string[] };

export function readTokens(el: Element): ProfTokens {
  const cs = getComputedStyle(el);
  const o: Record<string, string> = {};
  for (const n of NAMES) o[n.replace(/-([a-z0-9])/g, (_, c: string) => c.toUpperCase())] = cs.getPropertyValue(`--${n}`).trim();
  const zones = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => o[`profZone${i}`]);
  return { ...(o as unknown as Omit<ProfTokens, "zones">), zones };
}

export function niceStep(raw: number): number {
  const e = 10 ** Math.floor(Math.log10(raw));
  const f = raw / e;
  return (f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10) * e;
}
