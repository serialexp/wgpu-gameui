// The document model behind CodeView and CodeEditor (an addition; upstream keeps none).
//
// Upstream tokenizes the whole source and splits it into lines on every render, so a
// keystroke in a 100 000-line file re-scans all of it. A CodeDoc keeps the lines, their
// offsets and their tokens, and an update re-scans only what changed:
//
// - `update(next)` finds the changed span (common prefix and suffix, compared in native
//   string slices), replaces only the lines it touches, and shifts the offsets after them.
// - Tokens are kept per line with the scanner state each line ends in (`tokenizeLine`), valid
//   below a frontier and filled lazily, as far as a reader asks (`tokens(i)`). An update
//   re-scans from just before the change until a line starts in the state it started in
//   before (then the rest is unchanged and shifted), or for at most `EAGER_LINES` lines, after
//   which the frontier stops there and the rest is re-scanned when shown.
// - Completion's word index (each line's identifiers, how often each word occurs, and where it
//   first occurs) is built on first use and then kept up to date the same way.
//
// `stats` counts the work (lines tokenized, lines split, words indexed), for the scale tests.

import { LINE_START, type LineState, lineWords, type SyntaxToken, sameState, tokenizeLine } from "./syntax.ts";

/** Lines an update re-tokenizes at most before leaving the rest for when it's shown. */
export const EAGER_LINES = 1000;

/**
 * A line longer than this (minified code, a data blob) is plain text in pieces of this length: a row
 * mounts an element per token, and tens of thousands of them take the browser seconds to lay out.
 * Not one piece, as Chromium draws nothing of a run of a few million characters.
 */
export const LONG_LINE = 10_000;

function plainPieces(line: string): SyntaxToken[] {
  const out: SyntaxToken[] = [];
  for (let a = 0; a < line.length; ) {
    let b = Math.min(line.length, a + LONG_LINE);
    // Not between the halves of a surrogate pair.
    if (b < line.length && (line.charCodeAt(b) & 0xfc00) === 0xdc00) b++;
    out.push([line.slice(a, b), null]);
    a = b;
  }
  return out;
}

/** Characters compared per native slice when looking for the changed span. */
const CHUNK = 2048;

/** Length of the common prefix of `a` and `b`. */
export function commonPrefix(a: string, b: string): number {
  const n = Math.min(a.length, b.length);
  let i = 0;
  while (i + CHUNK <= n && a.slice(i, i + CHUNK) === b.slice(i, i + CHUNK)) i += CHUNK;
  while (i < n && a.charCodeAt(i) === b.charCodeAt(i)) i++;
  return i;
}

/** Length of the common suffix of `a` and `b`, at most `max`. */
export function commonSuffix(a: string, b: string, max: number): number {
  let i = 0;
  const al = a.length;
  const bl = b.length;
  while (i + CHUNK <= max && a.slice(al - i - CHUNK, al - i) === b.slice(bl - i - CHUNK, bl - i)) i += CHUNK;
  while (i < max && a.charCodeAt(al - 1 - i) === b.charCodeAt(bl - 1 - i)) i++;
  return i;
}

/** Display columns of `line` with tabs expanded to `tabSize` stops. */
export function displayCols(line: string, tabSize: number): number {
  if (line.indexOf("\t") < 0) return line.length;
  let c = 0;
  for (let i = 0; i < line.length; i++) c = line[i] === "\t" ? c + tabSize - (c % tabSize) : c + 1;
  return c;
}

/** What an update changed: old lines [from, oldEnd) became new lines [from, newEnd). */
export interface DocChange {
  from: number;
  oldEnd: number;
  newEnd: number;
}

function sameTokens(a: readonly SyntaxToken[], b: readonly SyntaxToken[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) if (a[i][0] !== b[i][0] || a[i][1] !== b[i][1]) return false;
  return true;
}

export class CodeDoc {
  text = "";
  lang: string;
  lines: string[] = [""];
  /** Offset of each line's first character in `text`. */
  starts: number[] = [0];
  /** Tokens and end state per line, valid below `frontier`. */
  private toks: (SyntaxToken[] | undefined)[] = [];
  private ends: LineState[] = [];
  frontier = 0;
  private cols: number[] = [0];
  private tabSize: number;
  private maxCol = 0;
  /** The word index, once completion has asked for it. */
  private words: string[][] | null = null;
  private counts = new Map<string, number>();
  /** The indexed words by their first character, folded to lower case. */
  private byInitial = new Map<number, Set<string>>();
  /** The words first seen on each line above `wordFrontier`, to forget them when it moves up. */
  private firstLines: string[][] = [];
  /** Word → line × 65536 + its index among that line's words, for words first seen above `wordFrontier`. */
  private first = new Map<string, number>();
  private wordFrontier = 0;
  readonly stats = { linesTokenized: 0, linesSplit: 0, linesIndexed: 0 };
  /** Whether `update` has run: the first one splits everything. */
  private started = false;

  constructor(text: string, lang: string, tabSize = 4) {
    this.lang = lang;
    this.tabSize = tabSize;
    this.update(text);
  }

  get count(): number {
    return this.lines.length;
  }

  /** The longest line's display width, in columns. */
  get maxCols(): number {
    return this.maxCol;
  }

  /** The line holding offset `p` (the last line for `p` at or past the end). */
  lineOf(p: number): number {
    const s = this.starts;
    let lo = 0;
    let hi = s.length - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (s[m] <= p) lo = m;
      else hi = m - 1;
    }
    return lo;
  }

  setLang(lang: string): void {
    if (lang === this.lang) return;
    this.lang = lang;
    this.toks = [];
    this.ends = [];
    this.frontier = 0;
    if (this.words) this.buildWords();
  }

  setTabSize(tabSize: number): void {
    if (tabSize === this.tabSize) return;
    this.tabSize = tabSize;
    this.cols = this.lines.map((l) => displayCols(l, tabSize));
    this.maxCol = this.cols.reduce((m, c) => Math.max(m, c), 0);
  }

  /** Line `i`'s tokens, scanning down to it first if it is past the frontier. */
  tokens(i: number): SyntaxToken[] {
    if (i < 0 || i >= this.lines.length) return [];
    while (this.frontier <= i) this.scan(this.frontier);
    return this.toks[i] as SyntaxToken[];
  }

  private scan(j: number): void {
    const st = j === 0 ? LINE_START : this.ends[j - 1];
    const r = tokenizeLine(this.text, this.starts[j], this.lines[j], this.lang, st);
    // Scanned all the same: the lines after it start in the state it ends in.
    this.toks[j] = this.lines[j].length > LONG_LINE ? plainPieces(this.lines[j]) : r.toks;
    this.ends[j] = r.end;
    this.frontier = j + 1;
    this.stats.linesTokenized++;
  }

  /** Make `next` the text; returns what changed, or null when nothing did. */
  update(next: string): DocChange | null {
    const prev = this.text;
    if (prev === next && this.started) return null;
    const first = !this.started;
    this.started = true;
    const a = first ? 0 : commonPrefix(prev, next);
    const suf = first ? 0 : commonSuffix(prev, next, Math.min(prev.length, next.length) - a);
    const la = first ? 0 : this.lineOf(a);
    const ob = first ? 1 : this.lineOf(prev.length - suf) + 1;
    let e = next.indexOf("\n", next.length - suf);
    if (e < 0) e = next.length;
    const block = next.slice(this.starts[la], e).split("\n");
    this.stats.linesSplit += block.length;
    const nb = la + block.length;
    const shift = next.length - prev.length;

    // Lines, offsets and widths.
    const oldLines = this.lines;
    this.lines = oldLines.slice(0, la).concat(block, oldLines.slice(ob));
    const starts = this.starts.slice(0, la + 1);
    for (let k = 0; k < block.length - 1; k++) starts.push(starts[la + k] + block[k].length + 1);
    for (let k = ob; k < oldLines.length; k++) starts.push(this.starts[k] + shift);
    this.starts = starts;
    const blockCols = block.map((l) => displayCols(l, this.tabSize));
    let lost = false;
    for (let k = la; k < ob; k++) if (this.cols[k] === this.maxCol) lost = true;
    this.cols = this.cols.slice(0, la).concat(blockCols, this.cols.slice(ob));
    if (lost) this.maxCol = this.cols.reduce((m, c) => Math.max(m, c), 0);
    else for (const c of blockCols) if (c > this.maxCol) this.maxCol = c;
    this.text = next;

    if (this.words) this.reindex(la, ob, block, oldLines);
    this.retokenize(a, la, ob, nb, oldLines.length);
    return { from: la, oldEnd: ob, newEnd: nb };
  }

  /** Tokens after an update that replaced old lines [la, ob) with new lines [la, nb). */
  private retokenize(a: number, la: number, ob: number, nb: number, oldCount: number): void {
    // JSON's property look-ahead reads 8 characters on, possibly from the line before.
    const s = Math.min(la, this.lineOf(Math.max(0, a - 9)));
    const oldF = this.frontier;
    if (s >= oldF) {
      // Nothing there was scanned yet: the frontier stands.
      this.toks.length = Math.min(this.toks.length, oldF);
      this.ends.length = Math.min(this.ends.length, oldF);
      return;
    }
    const oldToks = this.toks;
    const oldEnds = this.ends;
    this.toks = oldToks.slice(0, s);
    this.ends = oldEnds.slice(0, s);
    this.frontier = s;
    const n = this.lines.length;
    for (let j = s; j < n; j++) {
      if (j >= nb) {
        // Past the change: the old line k is this one. If it starts in the state it started in
        // before, the rest scans as it did.
        const k = j - nb + ob;
        if (k < oldF && k < oldCount) {
          const was = k === 0 ? LINE_START : oldEnds[k - 1];
          const now = j === 0 ? LINE_START : this.ends[j - 1];
          if (sameState(was, now)) {
            for (let q = k; q < oldF; q++) {
              this.toks.push(oldToks[q]);
              this.ends.push(oldEnds[q]);
            }
            this.frontier = j + (oldF - k);
            return;
          }
        } else if (k >= oldF) return;
      }
      if (j - s >= EAGER_LINES) return;
      this.scan(j);
      // A line whose tokens came out as before keeps its array, so a view can tell it's unchanged.
      const k = j < la ? j : j >= nb ? j - nb + ob : -1;
      const was = k >= 0 && k < oldF ? oldToks[k] : undefined;
      if (was && sameTokens(was, this.toks[j] as SyntaxToken[])) this.toks[j] = was;
    }
  }

  // ---- Completion's word index -----------------------------------------------------------

  private addWord(w: string): void {
    const c = this.counts.get(w) ?? 0;
    this.counts.set(w, c + 1);
    if (c === 0) {
      const key = foldCode(w.charCodeAt(0));
      let b = this.byInitial.get(key);
      if (!b) this.byInitial.set(key, (b = new Set()));
      b.add(w);
    }
  }

  private dropWord(w: string): void {
    const c = (this.counts.get(w) ?? 0) - 1;
    if (c > 0) {
      this.counts.set(w, c);
      return;
    }
    this.counts.delete(w);
    this.byInitial.get(foldCode(w.charCodeAt(0)))?.delete(w);
    this.first.delete(w);
  }

  private buildWords(): void {
    this.words = this.lines.map((l) => lineWords(l, this.lang));
    this.stats.linesIndexed += this.lines.length;
    this.counts.clear();
    this.byInitial.clear();
    for (const ws of this.words) for (const w of ws) this.addWord(w);
    this.first.clear();
    this.firstLines = [];
    this.wordFrontier = 0;
  }

  private reindex(la: number, ob: number, block: string[], oldLines: string[]): void {
    const words = this.words as string[][];
    for (let k = la; k < ob && k < oldLines.length; k++) for (const w of words[k]) this.dropWord(w);
    const fresh = block.map((l) => lineWords(l, this.lang));
    this.stats.linesIndexed += block.length;
    for (const ws of fresh) for (const w of ws) this.addWord(w);
    this.words = words.slice(0, la).concat(fresh, words.slice(ob));
    // First occurrences at or below the change may have moved: forget them (the words first
    // seen on each of those lines, not the whole map), and scan from there again when asked.
    if (this.wordFrontier > la) {
      for (let j = la; j < this.firstLines.length; j++) {
        for (const w of this.firstLines[j]) {
          const at = this.first.get(w);
          if (at !== undefined && Math.floor(at / 65536) === j) this.first.delete(w);
        }
      }
      this.firstLines.length = la;
      this.wordFrontier = la;
    }
  }

  /**
   * The document's identifiers (3+ characters, not keywords) that start with `prefix`
   * (case-insensitively), other than `prefix` itself and the words in `skip`, in the order they
   * first occur: the first `limit` of them. Upstream's `identifiers()` order, without scanning
   * the whole document per keystroke: the candidates come from the words sharing the prefix's
   * first letter, and first occurrences from a scan that only goes as far as it must.
   */
  identifiersFrom(prefix: string, limit: number, skip: ReadonlySet<string>): string[] {
    if (limit <= 0) return [];
    if (!this.words) this.buildWords();
    const words = this.words as string[][];
    const lo = prefix.toLowerCase();
    const pool = lo ? this.byInitial.get(foldCode(lo.charCodeAt(0))) : this.counts.keys();
    if (!pool) return [];
    const want = new Set<string>();
    for (const w of pool) if (w !== prefix && !skip.has(w) && startsWithFolded(w, lo)) want.add(w);
    if (!want.size) return [];
    const need = Math.min(limit, want.size);
    let known = 0;
    for (const w of want) if (this.first.has(w)) known++;
    // Words not yet placed first occur at or below the word frontier: scan on until enough are.
    while (known < need && this.wordFrontier < words.length) {
      const j = this.wordFrontier++;
      const ws = words[j];
      const seen: string[] = [];
      for (let k = 0; k < ws.length; k++) {
        const w = ws[k];
        if (!this.first.has(w)) {
          this.first.set(w, j * 65536 + Math.min(k, 65535));
          seen.push(w);
          if (want.has(w)) known++;
        }
      }
      this.firstLines.push(seen);
    }
    const placed = [...want].filter((w) => this.first.has(w));
    placed.sort((x, y) => (this.first.get(x) as number) - (this.first.get(y) as number));
    return placed.slice(0, limit);
  }
}

/** A character code folded to lower case (identifiers are ASCII). */
function foldCode(c: number): number {
  return c >= 65 && c <= 90 ? c + 32 : c;
}

/** Whether `w` starts with `lo` (lower case), ignoring case, without allocating. */
function startsWithFolded(w: string, lo: string): boolean {
  if (w.length < lo.length) return false;
  for (let i = 0; i < lo.length; i++) if (foldCode(w.charCodeAt(i)) !== lo.charCodeAt(i)) return false;
  return true;
}
