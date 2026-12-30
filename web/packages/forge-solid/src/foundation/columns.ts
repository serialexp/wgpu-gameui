// Columns of whole blocks, balanced the way CSS multi-column layout balances them, but computed, so
// a component can mount only the blocks in view (a windowed list can't flow through CSS columns).

/** How many columns of at least `min` px, `gap` px apart, fit in `width` (CSS `column-width`), and how wide each is. */
export function columnFit(width: number, min: number, gap: number): { count: number; width: number } {
  const count = Math.max(1, Math.floor((width + gap) / (min + gap)));
  return { count, width: Math.max(0, (width - gap * (count - 1)) / count) };
}

/** Fill columns in order up to `limit` px; the number of columns used. Writes each block's column to `out`. */
function fill(heights: ArrayLike<number>, limit: number, out: Int32Array): number {
  let col = 0;
  let used = 0;
  for (let i = 0; i < heights.length; i++) {
    if (used > 0 && used + heights[i] > limit) {
      col++;
      used = 0;
    }
    used += heights[i];
    out[i] = col;
  }
  return col + 1;
}

/**
 * The column of each block, in reading order (down, then across), for the lowest column height
 * that fits them in `count` columns without splitting one. This is `column-fill: balance` with
 * `break-inside: avoid`.
 */
export function balanceColumns(heights: ArrayLike<number>, count: number): Int32Array {
  const out = new Int32Array(heights.length);
  if (count <= 1 || !heights.length) return out;
  let total = 0;
  let tallest = 0;
  for (let i = 0; i < heights.length; i++) {
    total += heights[i];
    tallest = Math.max(tallest, heights[i]);
  }
  let lo = Math.max(tallest, total / count);
  let hi = total;
  if (fill(heights, lo, out) <= count) return out;
  while (hi - lo > 0.01) {
    const mid = (lo + hi) / 2;
    if (fill(heights, mid, out) <= count) hi = mid;
    else lo = mid;
  }
  fill(heights, hi, out);
  return out;
}

/** Text widths in one font, summed from cached character widths (kerning ignored): cheap enough for thousands of labels. */
export function createTextRuler(font: string | null): (text: string) => number {
  const ctx = font ? document.createElement("canvas").getContext("2d") : null;
  if (ctx && font) ctx.font = font;
  const widths = new Map<string, number>();
  return (text) => {
    let sum = 0;
    for (const ch of text) {
      let w = widths.get(ch);
      if (w === undefined) {
        // Without layout (jsdom) there is no font to measure.
        w = ctx ? ctx.measureText(ch).width : 6;
        widths.set(ch, w);
      }
      sum += w;
    }
    return sum;
  };
}

/** The lines `text` takes in `room` px, broken at spaces and after hyphens. */
export function lineCount(text: string, room: number, width: (s: string) => number): number {
  if (width(text) <= room) return 1;
  const space = width(" ");
  let lines = 1;
  let used = 0;
  let gap = 0;
  for (const word of text.split(/(?<=-)|\s+/)) {
    if (!word) continue;
    const w = width(word);
    if (used > 0 && used + gap + w > room) {
      lines++;
      used = w;
    } else used += gap + w;
    gap = word.endsWith("-") ? 0 : space;
  }
  return lines;
}
