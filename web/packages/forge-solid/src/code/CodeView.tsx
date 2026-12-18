// Port of components/code/CodeView.jsx (Forge DS snapshot 1797569150-6948).
//
// Read-only highlighted code, numbered down the left. Geometry from agent-ui's tool-output
// listing (transcript_cards.rs Row::Listing): 12px side pad, 30px right-aligned number column,
// 10px gap, numbers in --code-number. Marked lines wash the whole row, gutter included.
//
// Deviation (scale): past `HIGHLIGHT_ALL` lines the listing is cut into chunks of `CHUNK`
// lines. Only the chunks near the view (an IntersectionObserver with `CHUNK_MARGIN` px of
// margin, on whatever scrolls the listing) render highlighted rows; the others hold their lines
// as one plain block (numbers and text, the variable ink) under `content-visibility: auto`, so
// the whole text stays in the document — selection, copy and find-in-page see all of it — while
// only what is near the view is tokenized, built and laid out. A chunk holding the selection's
// ends, a marked line or the current line stays highlighted. With `wrap` a plain chunk is one
// untokenized row per line instead, since wrapped lines would misalign one block of numbers. Tokens come from a CodeDoc, so a new `code` re-scans only what
// changed. Up to `HIGHLIGHT_ALL` lines every row is highlighted, as upstream.

import { createMemo, createSignal, For, type JSX, mergeProps, onCleanup, onMount, Show, untrack } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { NO_LAYOUT_VIEW, scrollParent } from "../foundation/virtual.ts";
import { CodeDoc } from "./codeDoc.ts";
import { type SyntaxToken, synColor } from "./syntax.ts";

export type CodeLanguage = "rust" | "lua" | "wgsl" | "js" | "ts" | "json" | "plain";
export type CodeMark = "error" | "warning" | "info" | "added" | "removed";

export const GUT = 52;

export interface CodeMarkStyle {
  row: string | null;
  ink: string;
  label?: string;
}

export const MARKS: Record<CodeMark, CodeMarkStyle> = {
  error: { row: "var(--log-error-row)", ink: "var(--danger-text)", label: "Error" },
  warning: { row: "var(--log-warn-row)", ink: "var(--warn-meta)", label: "Warning" },
  info: { row: null, ink: "var(--syn-function)", label: "Info" },
  added: { row: "var(--code-added-row)", ink: "var(--ok-chip-ink)" },
  removed: { row: "var(--code-removed-row)", ink: "var(--danger-soft-ink)" },
};

const SIZES = { dense: { font: "var(--text-dense)", lh: 13 }, body: { font: "var(--text-body)", lh: 18 } };

/** Lines up to which every row is highlighted (upstream's rendering). */
export const HIGHLIGHT_ALL = 512;
/** Lines per chunk past that. */
export const CHUNK = 64;
/** px beyond the view in which chunks are highlighted. */
export const CHUNK_MARGIN = 600;

/** The sticky number column's style: `wash` is the row's wash, `color` the number's ink. */
export const codeGutter = (wash: string | null | undefined, color: string): SxStyle => ({
  position: "sticky",
  left: 0,
  zIndex: 2,
  flex: "none",
  width: `${GUT}px`,
  boxSizing: "border-box",
  paddingRight: "10px",
  textAlign: "right",
  color,
  background: wash ? `linear-gradient(${wash}, ${wash}), var(--code-bg)` : "var(--code-bg)",
  userSelect: "none",
  fontVariantNumeric: "tabular-nums",
});

const squiggle = (sev: string | undefined): SxStyle => ({
  textDecorationLine: "underline",
  textDecorationStyle: "wavy",
  textDecorationColor: (MARKS[sev as CodeMark] || MARKS.error).ink,
  textDecorationSkipInk: "none",
  textUnderlineOffset: "3px",
  textDecorationThickness: "1px",
});

/** A column range on one line drawn with a wavy underline: [a, b) in characters. */
export interface CodeSquiggle {
  a: number;
  b: number;
  severity?: string;
}

/** Tokens of one line → spans; `ds` column ranges get a wavy underline. */
export function paintTokens(toks: readonly SyntaxToken[], ds: readonly CodeSquiggle[] = []): JSX.Element[] {
  if (!ds.length) return toks.map(([t, c]) => <span style={{ color: synColor(c) }}>{t}</span>);
  const out: JSX.Element[] = [];
  let o = 0;
  for (const [t, c] of toks) {
    const cuts = new Set([0, t.length]);
    for (const d of ds) {
      for (const x of [d.a - o, d.b - o]) if (x > 0 && x < t.length) cuts.add(x);
    }
    const cs = [...cuts].sort((x, y) => x - y);
    for (let j = 0; j < cs.length - 1; j++) {
      const s = o + cs[j];
      const e = o + cs[j + 1];
      const d = ds.find((q) => s >= q.a && e <= q.b);
      out.push(<span style={sx({ color: synColor(c) }, d ? squiggle(d.severity) : null)}>{t.slice(cs[j], cs[j + 1])}</span>);
    }
    o += t.length;
  }
  return out;
}

/** Read-only highlighted code with a sticky line-number gutter (agent-ui tool-output listing geometry). */
export interface CodeViewProps {
  code?: string;
  language?: CodeLanguage;
  /** Number of the first line, for excerpts ("sed -n 120,160p"). Default 1. */
  start?: number;
  numbers?: boolean;
  /** Soft-wrap long lines instead of scrolling sideways. */
  wrap?: boolean;
  /** Line number → mark; washes the row and tints its number. */
  marks?: Record<number, CodeMark>;
  /** Line number to show as the current line. */
  current?: number;
  /** "dense" 10.5/13 (listings, default) or "body" 12/18 (editor size). */
  size?: "dense" | "body";
  height?: number | string;
  maxHeight?: number | string;
  /** React-form style for the box, applied last. */
  style?: SxStyle;
}

const px = (v: number | string | undefined) => (typeof v === "number" ? `${v}px` : v);

/** `[lo, hi)` as an array. */
function range(lo: number, hi: number): number[] {
  const out = new Array<number>(Math.max(0, hi - lo));
  for (let k = 0; k < out.length; k++) out[k] = lo + k;
  return out;
}

export function CodeView(rawProps: CodeViewProps): JSX.Element {
  const props = mergeProps(
    {
      code: "",
      language: "plain" as CodeLanguage,
      start: 1,
      numbers: true,
      wrap: false,
      marks: {} as Record<number, CodeMark>,
      size: "dense" as const,
    },
    rawProps,
  );
  const z = () => SIZES[props.size] || SIZES.dense;
  const source = () => props.code.replace(/\n$/, "");
  const doc = new CodeDoc(untrack(source), untrack(() => props.language));
  // Bumped whenever the doc changes; every reader of the doc reads it first.
  let edits = 0;
  const version = createMemo(() => {
    doc.setLang(props.language);
    doc.update(source());
    return ++edits;
  });
  const count = createMemo(() => {
    version();
    return doc.count;
  });

  const codeStyle = createMemo(
    (): SxStyle => ({
      flex: props.wrap ? 1 : "none",
      minWidth: 0,
      whiteSpace: props.wrap ? "pre-wrap" : "pre",
      overflowWrap: "anywhere",
      paddingRight: "12px",
      userSelect: "text",
    }),
  );
  const spacer = sx({ width: "12px", flex: "none" });
  const codeSpan = createMemo(() => sx(codeStyle()));

  const row = (i: number) => {
    const n = () => props.start + i;
    const mark = () => MARKS[props.marks[n()]] as CodeMarkStyle | undefined;
    const wash = () => {
      const m = mark();
      return m ? m.row : props.current === n() ? "var(--code-line-current)" : null;
    };
    const numberInk = () => {
      const m = mark();
      return m ? m.ink : props.current === n() ? "var(--code-number-current)" : "var(--code-number)";
    };
    const toks = createMemo(() => {
      version();
      return doc.tokens(i);
    });
    return (
      <div
        data-code-row={i}
        style={sx({ display: "flex", minHeight: `${z().lh}px`, background: wash() || "transparent" })}
      >
        <Show when={props.numbers} fallback={<span style={spacer} />}>
          <span style={sx(codeGutter(wash(), numberInk()), { position: props.wrap ? "relative" : "sticky" })}>{n()}</span>
        </Show>
        <span style={codeSpan()}>{paintTokens(toks())}</span>
      </div>
    );
  };

  let box: HTMLDivElement | undefined;
  const chunked = () => count() > HIGHLIGHT_ALL;
  const chunkCount = () => Math.ceil(count() / CHUNK);
  const chunks = createMemo(() => (chunked() ? range(0, chunkCount()) : []));
  const all = createMemo(() => (chunked() ? [] : range(0, count())));

  // Which chunks are near the view, and which hold the selection's ends.
  const [near, setNear] = createSignal<ReadonlySet<number>>(new Set([0]), { equals: false });
  const [pinned, setPinned] = createSignal<ReadonlySet<number>>(new Set());
  const nearSet = new Set<number>([0]);
  let io: IntersectionObserver | null = null;
  const observed = new Map<Element, number>();
  const watch = (el: HTMLElement, c: number) => {
    observed.set(el, c);
    io?.observe(el);
    onCleanup(() => {
      observed.delete(el);
      io?.unobserve(el);
      if (nearSet.delete(c)) setNear(nearSet);
    });
  };
  onMount(() => {
    if (typeof IntersectionObserver === "undefined" || !box) {
      // No layout to ask (jsdom): highlight what an unscrolled view of NO_LAYOUT_VIEW px shows.
      const shown = Math.max(1, Math.ceil(NO_LAYOUT_VIEW / z().lh / CHUNK));
      for (let c = 0; c < shown; c++) nearSet.add(c);
      setNear(nearSet);
      return;
    }
    const own =
      props.height != null || props.maxHeight != null || props.style?.height != null || props.style?.maxHeight != null;
    const root = own ? box : scrollParent(box);
    io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          const c = observed.get(e.target);
          if (c == null) continue;
          if (e.isIntersecting) nearSet.add(c);
          else nearSet.delete(c);
        }
        setNear(nearSet);
      },
      { root, rootMargin: `${CHUNK_MARGIN}px 0px` },
    );
    for (const el of observed.keys()) io.observe(el);
    const sel = () => {
      const s = document.getSelection();
      const out = new Set<number>();
      for (const node of [s?.anchorNode, s?.focusNode]) {
        const el = node instanceof Element ? node : node?.parentElement;
        const chunk = el?.closest("[data-code-chunk]");
        if (chunk && box?.contains(chunk)) out.add(Number((chunk as HTMLElement).dataset.codeChunk));
      }
      const was = pinned();
      if (out.size !== was.size || [...out].some((c) => !was.has(c))) setPinned(out);
    };
    document.addEventListener("selectionchange", sel);
    onCleanup(() => {
      document.removeEventListener("selectionchange", sel);
      io?.disconnect();
      io = null;
    });
  });

  // Chunks holding a marked or the current line: a plain block can't wash one row.
  const flagged = createMemo(() => {
    const out = new Set<number>();
    for (const k of Object.keys(props.marks)) out.add(Math.floor((Number(k) - props.start) / CHUNK));
    if (props.current != null) out.add(Math.floor((props.current - props.start) / CHUNK));
    return out;
  });

  const plainRows = (lo: number, hi: () => number) => (
    <For each={range(lo, hi())}>
      {(i) => (
        <div data-code-plain="" style={sx({ display: "flex", minHeight: `${z().lh}px` })}>
          <Show when={props.numbers} fallback={<span style={spacer} />}>
            <span style={sx(codeGutter(null, "var(--code-number)"), { position: "relative" })}>{props.start + i}</span>
          </Show>
          <span style={sx({ color: "var(--syn-variable)" }, codeStyle())}>{(version(), doc.lines[i])}</span>
        </div>
      )}
    </For>
  );

  const chunk = (c: number) => {
    const lo = c * CHUNK;
    const hi = () => Math.min(count(), lo + CHUNK);
    const lit = createMemo(() => near().has(c) || pinned().has(c) || flagged().has(c));
    // The plain block's text, rebuilt only when one of the chunk's lines changed.
    let lastLines: string[] = [];
    let lastText = "";
    const plain = createMemo(() => {
      version();
      const lines = doc.lines.slice(lo, hi());
      if (lines.length !== lastLines.length || lines.some((l, k) => l !== lastLines[k])) {
        lastLines = lines;
        lastText = lines.join("\n");
      }
      return lastText;
    });
    const numbers = createMemo(() => {
      const out: string[] = [];
      for (let k = lo; k < hi(); k++) out.push(String(props.start + k));
      return out.join("\n");
    });
    const chunkStyle = () => {
      const h = (hi() - lo) * z().lh;
      return sx({ contentVisibility: "auto", containIntrinsicSize: `auto 0px auto ${h}px` });
    };
    return (
      <div ref={(el) => watch(el, c)} data-code-chunk={c} style={chunkStyle()}>
        <Show
          when={lit()}
          fallback={
            <Show
              when={!props.wrap}
              fallback={plainRows(lo, hi)}
            >
              <div data-code-plain="" style={sx({ display: "flex" })}>
                <Show when={props.numbers} fallback={<span style={spacer} />}>
                  <span style={sx(codeGutter(null, "var(--code-number)"), { whiteSpace: "pre" })}>{numbers()}</span>
                </Show>
                <span style={sx({ color: "var(--syn-variable)" }, codeStyle())}>{plain()}</span>
              </div>
            </Show>
          }
        >
          <For each={range(lo, hi())}>{(i) => row(i)}</For>
        </Show>
      </div>
    );
  };

  const wide = (): string | undefined => {
    if (props.wrap || !chunked()) return undefined;
    version();
    // Skipped chunks have no width, so the listing takes its longest line's.
    return `max(100%, calc(${doc.maxCols}ch + ${(props.numbers ? GUT : 12) + 12}px))`;
  };
  return (
    <div
      ref={box}
      style={sx(
        {
          background: "var(--code-bg)",
          border: "1px solid var(--well-border)",
          borderRadius: "var(--radius)",
          boxShadow: "var(--well-inset-row)",
          overflow: "auto",
          scrollbarWidth: "thin",
          height: px(props.height),
          maxHeight: px(props.maxHeight),
          fontFamily: "var(--font-mono)",
          fontSize: z().font,
          lineHeight: `${z().lh}px`,
        },
        props.style,
      )}
    >
      <div
        style={sx({
          width: props.wrap ? "auto" : "max-content",
          minWidth: wide() ?? "100%",
          padding: "6px 0",
          boxSizing: "border-box",
        })}
      >
        <For each={all()}>{(i) => row(i)}</For>
        <For each={chunks()}>{(c) => chunk(c)}</For>
      </div>
    </div>
  );
}

