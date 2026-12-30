// The lane body of a Timeline: where a frame sits, which key is under the pointer, and the painter
// that draws the keys of the rows in a region on one canvas.

import { inSel, lowerKey, type Row, type TimelineKey, upperKey } from "./model.ts";

/** px a track row is high. */
export const ROW = 20;
/** px before frame 0 and after the last frame. */
export const LPAD = 10;
/** px a key can be grabbed within, centred on it. */
export const GRAB = 12;

/** The centre of frame `t`'s cell, px from the lane's left edge. */
export const centreOf = (t: number, ppf: number): number => LPAD + (t + 0.5) * ppf;

/**
 * The key a press at `x` (px from the lane's left edge) grabs: the nearest within GRAB / 2. Of keys
 * on one pixel, the one that is drawn: a selected one, else the last.
 */
export function keyAt(
  keys: readonly TimelineKey[],
  x: number,
  ppf: number,
  sets: readonly ReadonlySet<number>[],
): TimelineKey | undefined {
  const f = (x - LPAD) / ppf - 0.5;
  const reach = GRAB / 2 / ppf;
  let best: TimelineKey | undefined;
  let bestD = Infinity;
  let bestSel = false;
  const end = upperKey(keys, f + reach);
  for (let i = lowerKey(keys, f - reach); i < end; i++) {
    const c = centreOf(keys[i].t, ppf);
    const d = Math.abs((ppf < 1 ? Math.round(c) : c) - x);
    const s = inSel(sets, keys[i].t);
    if (d < bestD || (d === bestD && (s || !bestSel))) {
      best = keys[i];
      bestD = d;
      bestSel = s;
    }
  }
  return best;
}

/** A row as the painter needs it. */
export interface LaneRow {
  row: Row;
  /** Its index in the list. */
  index: number;
  /** The selected frames it shows (`selOf`). */
  sets: readonly ReadonlySet<number>[];
  locked: boolean;
}

/** What is painted: a region of the lanes in px from the first row's top left, and how. */
export interface LaneRegion {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

export interface LaneView extends LaneRegion {
  ppf: number;
  dpr: number;
  /** Frames the selected, unlocked keys are being dragged by. */
  drag: number;
}

/** The colours keys are drawn in, as the canvas takes them. */
export interface LaneColours {
  key: string;
  quiet: string;
  selected: string;
  selectedEdge: string;
  glow: string;
}

const SHAPES = ["diamond", "circle", "square", "summary"] as const;
type Shape = (typeof SHAPES)[number];
const TONES = ["key", "quiet", "selected"] as const;
type Tone = (typeof TONES)[number];

/** px square a glyph is drawn in: the 8 px key turned 45° and its 6 px glow. */
const BOX = 28;

/** One key glyph, drawn as the DS's CSS draws it: fill, 1 px border, a light top edge or a glow. */
function drawGlyph(shape: Shape, tone: Tone, c: LaneColours, dpr: number): HTMLCanvasElement | null {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = Math.ceil(BOX * dpr);
  const g = canvas.getContext("2d");
  if (!g) return null;
  const size = shape === "circle" ? 8 : 7;
  // The box's edges sit on whole device pixels, and an odd box half a px right of the middle: there
  // the browser puts one in its 12 px grab box, and it centres the key in the lit frame column.
  const middle = (by: number) => Math.round((BOX / 2 + by - size / 2) * dpr) + (size / 2) * dpr;
  g.translate(middle(size % 2 ? 0.5 : 0), middle(0));
  g.scale(dpr, dpr);
  if (shape === "diamond" || shape === "summary") g.rotate(Math.PI / 4);
  const r = shape === "circle" ? 4 : shape === "summary" ? 0 : 1;
  /** The shape's box inset by `by`, moved down by `dy`. */
  const path = (by: number, dy = 0) => {
    const s = size - 2 * by;
    g.roundRect(-s / 2, -s / 2 + dy, s, s, Math.max(0, r - by));
  };
  const selected = tone === "selected";
  g.fillStyle = selected ? c.selected : tone === "quiet" ? c.quiet : c.key;
  if (selected && shape !== "summary") {
    // CSS blurs with a deviation of half the radius, as canvas does, but canvas ignores the scale.
    g.shadowColor = c.glow;
    g.shadowBlur = 6 * dpr;
  }
  // Half a device px in from the border's edge, or its soft edge would let the fill through.
  g.beginPath();
  path(0.5 / dpr);
  g.fill();
  g.shadowColor = "transparent";
  if (!selected && shape !== "summary") {
    // inset 0 1px 0: what the padding box covers and its copy 1 px lower doesn't.
    g.save();
    g.beginPath();
    path(1);
    g.clip();
    g.beginPath();
    g.rect(-size, -size, 2 * size, 2 * size);
    path(1, 1);
    g.fillStyle = "rgba(255,255,255,0.35)";
    g.fill("evenodd");
    g.restore();
  }
  g.strokeStyle = shape === "summary" ? "rgba(0,0,0,0.75)" : selected ? c.selectedEdge : "rgba(0,0,0,0.8)";
  g.lineWidth = 1;
  g.beginPath();
  path(0.5);
  g.stroke();
  return canvas;
}

/** Keys in a strip: a run of evenly spaced keys of one shape is stamped this many at a time. */
export const STRIP = 32;
/** px between keys past which few enough fit the view to stamp one by one. */
const STRIP_GAP = 16;

/** Draws lanes in one set of colours. Each glyph is drawn once, then stamped per key or per strip. */
export interface LanePainter {
  paint(ctx: CanvasRenderingContext2D, view: LaneView, rows: readonly LaneRow[]): void;
}

export function createLanePainter(colours: LaneColours): LanePainter {
  /** glyphs[shape][tone], for one pixel ratio. */
  let glyphs: Record<Shape, Record<Tone, HTMLCanvasElement | null>> | undefined;
  let glyphDpr = 0;
  /** Strips by glyph, gap and fade, for one pixel ratio and spacing. */
  const strips = new Map<string, HTMLCanvasElement | null>();
  let stripPx = 0;
  const glyphsAt = (dpr: number) => {
    if (!glyphs || dpr !== glyphDpr) {
      glyphDpr = dpr;
      strips.clear();
      glyphs = Object.fromEntries(
        SHAPES.map((s) => [s, Object.fromEntries(TONES.map((t) => [t, drawGlyph(s, t, colours, dpr)]))]),
      ) as Record<Shape, Record<Tone, HTMLCanvasElement | null>>;
    }
    return glyphs;
  };
  /**
   * STRIP keys `gap` units of `px` device px apart. The fade is in the strip, not put on it when it
   * is stamped: overlapping keys then add up exactly as they do one by one.
   */
  const stripOf = (glyph: HTMLCanvasElement, name: string, gap: number, px: number, alpha: number) => {
    if (px !== stripPx) {
      stripPx = px;
      strips.clear();
    }
    const id = `${name} ${gap} ${alpha}`;
    let strip = strips.get(id);
    if (strip === undefined) {
      strip = document.createElement("canvas");
      strip.width = glyph.width + Math.ceil((STRIP - 1) * gap * px);
      strip.height = glyph.height;
      const g = strip.getContext("2d");
      if (g) {
        g.globalAlpha = alpha;
        for (let i = 0; i < STRIP; i++) g.drawImage(glyph, Math.round(i * gap * px), 0);
      } else strip = null;
      strips.set(id, strip);
    }
    return strip;
  };

  const paintRow = (ctx: CanvasRenderingContext2D, v: LaneView, { row, index, sets, locked }: LaneRow) => {
    const keys = row.keys;
    if (!keys.length) return;
    const { ppf, dpr } = v;
    const mid = index * ROW + ROW / 2 - v.y0;
    const dim = !!row.tr.muted;
    const faint = dim || !!row.tr.locked;
    const drag = row.summary || locked ? 0 : v.drag;
    /** Where the key at `t` is drawn, px from the region's left edge. */
    const at = (t: number) => centreOf(drag && inSel(sets, t) ? t + drag : t, ppf) - v.x0;
    // Bars sit on whole device pixels, as the browser lays out thin boxes.
    const bar = (a: number, b: number, h: number) => {
      const l = Math.max(a, 0);
      const r = Math.min(b, v.x1 - v.x0);
      if (r > l) ctx.fillRect(l * dpr, Math.round((mid - h / 2) * dpr), (r - l) * dpr, Math.max(1, Math.round(h * dpr)));
    };
    if (keys.length > 1) {
      ctx.fillStyle = faint ? "rgba(255,255,255,0.08)" : row.summary ? "rgba(255,255,255,0.16)" : "rgba(255,255,255,0.28)";
      bar(at(keys[0].t), at(keys[keys.length - 1].t), 1);
    }

    // Every key that can show in the region, wherever the drag has it.
    const reach = BOX / 2 / ppf;
    const from = lowerKey(keys, (v.x0 - LPAD) / ppf - 0.5 - reach - Math.max(0, drag));
    const to = upperKey(keys, (v.x1 - LPAD) / ppf - 0.5 + reach - Math.min(0, drag));

    // Hold bars, runs of them as one rectangle; the first may start before the region.
    ctx.fillStyle = faint ? "rgba(255,255,255,0.12)" : "rgba(255,255,255,0.36)";
    let runA = 0;
    let runB = -1;
    for (let i = Math.max(0, from - 1); i < to && i + 1 < keys.length; i++) {
      if (keys[i].interp !== "hold") continue;
      const a = at(keys[i].t);
      const b = at(keys[i + 1].t);
      if (a === runB) runB = b;
      else {
        if (runB > runA) bar(runA, runB, 3);
        runA = a;
        runB = b;
      }
    }
    if (runB > runA) bar(runA, runB, 3);

    const half = (BOX / 2) * dpr;
    const y = Math.round(mid * dpr - half);
    const set = glyphsAt(dpr);
    const plain: Tone = row.summary || row.tr.locked ? "quiet" : "key";
    const alpha = dim ? 0.45 : 1;
    // Keys stand on whole units: a frame, or below 1 px per frame a px, which holds one key.
    const perFrame = ppf >= 1;
    const px = (perFrame ? ppf : 1) * dpr;
    const xOf = (u: number) => Math.round(((perFrame ? centreOf(u, ppf) : u) - v.x0) * dpr - half);
    // The run being gathered: `n` keys from unit `u0`, `gap` apart. Runs break at whole strips
    // counted from unit 0, so a key is in the same strip wherever the region starts.
    let shape: Shape = "diamond";
    let tone: Tone = plain;
    let u0 = 0;
    let gap = 0;
    let n = 0;
    const flush = () => {
      const glyph = set[shape][tone];
      if (glyph && n) {
        const strip = n === STRIP ? stripOf(glyph, `${shape} ${tone}`, gap, px, alpha) : null;
        if (strip) {
          ctx.globalAlpha = 1;
          ctx.drawImage(strip, xOf(u0), y);
        } else {
          ctx.globalAlpha = alpha;
          for (let i = 0; i < n; i++) ctx.drawImage(glyph, xOf(u0 + i * gap), y);
        }
      }
      n = 0;
    };
    const add = (k: TimelineKey, u: number) => {
      const s: Shape = row.summary ? "summary" : k.interp === "hold" ? "square" : k.interp === "linear" ? "circle" : "diamond";
      const step = n === 1 ? u - u0 : gap;
      const span = STRIP * step;
      const joins =
        n > 0 &&
        s === shape &&
        u === u0 + n * step &&
        step * px <= STRIP_GAP * dpr &&
        Math.floor(u / span) === Math.floor(u0 / span);
      if (!joins) {
        flush();
        shape = s;
        u0 = u;
      } else gap = step;
      n++;
    };
    // Selected keys go on top. Below 1 px per frame, one key per pixel: the last there.
    for (const selected of sets.length ? [false, true] : [false]) {
      tone = selected ? "selected" : plain;
      const by = selected ? drag : 0;
      let held: TimelineKey | undefined;
      let heldPx = 0;
      for (let i = from; i < to; i++) {
        const k = keys[i];
        if (sets.length && inSel(sets, k.t) !== selected) continue;
        if (perFrame) {
          add(k, k.t + by);
          continue;
        }
        const at = Math.round(centreOf(k.t + by, ppf));
        if (held && at !== heldPx) add(held, heldPx);
        held = k;
        heldPx = at;
      }
      if (held) add(held, heldPx);
      flush();
    }
    ctx.globalAlpha = 1;
  };

  return {
    paint(ctx, view, rows) {
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
      for (const r of rows) paintRow(ctx, view, r);
    },
  };
}
