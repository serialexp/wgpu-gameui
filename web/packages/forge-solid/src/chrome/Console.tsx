// Port of components/chrome/Console.jsx (Forge DS snapshot 1797569150-6948).
//
// Log body for a bottom dock. Consecutive identical lines collapse into one with a ×n count.
// Follows the tail while scrolled to the bottom; scrolling up pauses and shows a "↓ n new" key.
// lines = [{ t, level: "debug"|"info"|"warn"|"error", msg, source?, detail? }]
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"). Rows are upstream's fixed 19px;
// the one open row adds its detail's measured height. Only the rows in view of the log's scroller,
// plus the overscan, are mounted, so a 10 000-line log costs one pass over the lines per change
// of the filters and a screenful of rows. Appending lines (a new `lines` array that keeps the old
// one's lines as its start) costs only the lines appended: rows, counts and offsets are extended,
// not rebuilt.

import {
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  on,
  onCleanup,
  Show,
  untrack,
} from "solid-js";
import { FilterChip } from "../keys/FilterChip.tsx";
import { SearchField } from "../forms/SearchField.tsx";
import { sx } from "../foundation/sx.ts";
import { createVirtualWindow } from "../foundation/virtual.ts";
import { Icon } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

export type ConsoleLevel = "debug" | "info" | "warn" | "error";

export interface ConsoleLine {
  /** Timestamp as displayed: "12:04:09" */
  t: string;
  level: ConsoleLevel;
  msg: string;
  /** Subsystem tag, right-aligned: "shader", "physics" */
  source?: string;
  /** Stack trace / extra text — makes the row expandable. */
  detail?: string;
}

/** Log body for a bottom dock: level filter chips with counts, search, collapsed repeats, tail-follow. Put it inside DockPanel. */
export interface ConsoleProps {
  lines?: ConsoleLine[];
  onClear?: () => void;
  /** Merge consecutive identical lines into one with a ×n count. Default true. */
  collapse?: boolean;
  /** Which levels start visible. Debug is off by default. */
  defaultLevels?: Partial<Record<ConsoleLevel, boolean>>;
  /** Fixed height in px; otherwise fills the parent. */
  height?: number;
}

/** A shown row: a line, or a run of identical lines collapsed into it. */
export interface ConsoleRow extends ConsoleLine {
  /** Index of the run's first line. */
  id: number;
  /** Index of the run's last line. */
  last: number;
  /** Lines in the run. */
  n: number;
}

const LEVELS: ConsoleLevel[] = ["debug", "info", "warn", "error"];
const LV: Record<ConsoleLevel, { tag: string; msg: string; row: string | null }> = {
  debug: { tag: "var(--ink-disabled)", msg: "var(--ink-glyph)", row: null },
  info: { tag: "var(--ink-caption)", msg: "var(--ink-cell)", row: null },
  warn: { tag: "var(--warn-meta)", msg: "var(--warn-banner-ink)", row: "var(--log-warn-row)" },
  error: { tag: "var(--danger-text)", msg: "var(--danger-soft-ink)", row: "var(--log-error-row)" },
};
/** Upstream's row height. */
export const CONSOLE_ROW = 19;

/**
 * Add `lines[from..]` to `out`: level and text filters, then consecutive identical lines collapsed.
 * A run continuing into `out`'s last row from before `from` gets a fresh row object, so a row
 * already handed out (and rendered) is never changed in place.
 */
function addRows(
  out: ConsoleRow[],
  lines: readonly ConsoleLine[],
  from: number,
  levels: Partial<Record<ConsoleLevel, boolean>>,
  q: string,
  collapse: boolean,
) {
  const ql = q.toLowerCase();
  const before = out.length;
  let copied = false;
  for (let i = from; i < lines.length; i++) {
    const l = lines[i];
    if (!levels[l.level]) continue;
    if (q && !`${l.msg} ${l.source || ""}`.toLowerCase().includes(ql)) continue;
    let prev = out[out.length - 1];
    if (collapse && prev && prev.level === l.level && prev.msg === l.msg && prev.source === l.source) {
      if (out.length === before && !copied) {
        prev = { ...prev };
        out[out.length - 1] = prev;
        copied = true;
      }
      prev.n++;
      prev.t = l.t;
      prev.last = i;
      continue;
    }
    out.push({ ...l, n: 1, id: i, last: i });
  }
}

/** The rows a log shows: level and text filters, then consecutive identical lines collapsed. One pass. */
export function consoleRows(
  lines: readonly ConsoleLine[],
  levels: Partial<Record<ConsoleLevel, boolean>>,
  q: string,
  collapse: boolean,
): ConsoleRow[] {
  const out: ConsoleRow[] = [];
  addRows(out, lines, 0, levels, q, collapse);
  return out;
}

/** Whether `next` keeps all of `prev`'s lines as its start (an append), judged by its ends. */
function extendsLines(prev: readonly ConsoleLine[], next: readonly ConsoleLine[]): boolean {
  return (
    prev.length > 0 &&
    next.length >= prev.length &&
    next[0] === prev[0] &&
    next[prev.length - 1] === prev[prev.length - 1]
  );
}

/**
 * `consoleRows` kept up to date across calls: when the filters are unchanged and the new `lines`
 * extends the previous ones, only the appended lines are read and the same array is returned,
 * extended. Anything else rebuilds it.
 */
export function createConsoleRows() {
  let src: readonly ConsoleLine[] = [];
  let key: unknown[] = [];
  let rows: ConsoleRow[] = [];
  return (
    lines: readonly ConsoleLine[],
    levels: Partial<Record<ConsoleLevel, boolean>>,
    q: string,
    collapse: boolean,
  ): ConsoleRow[] => {
    const next = [levels, q, collapse];
    const same = next.every((v, i) => v === key[i]);
    if (same && lines === src) return rows;
    if (same && extendsLines(src, lines)) addRows(rows, lines, src.length, levels, q, collapse);
    else rows = consoleRows(lines, levels, q, collapse);
    src = lines;
    key = next;
    return rows;
  };
}

/** Per-level line counts, kept up to date the same way: an append counts only the lines appended. */
function createLevelCounts() {
  let src: readonly ConsoleLine[] = [];
  let c: Record<ConsoleLevel, number> = { debug: 0, info: 0, warn: 0, error: 0 };
  return (lines: readonly ConsoleLine[]): Record<ConsoleLevel, number> => {
    let from = 0;
    if (lines === src) return c;
    if (extendsLines(src, lines)) {
      from = src.length;
      c = { ...c };
    } else c = { debug: 0, info: 0, warn: 0, error: 0 };
    for (let i = from; i < lines.length; i++) c[lines[i].level] = (c[lines[i].level] || 0) + 1;
    src = lines;
    return c;
  };
}

/**
 * Row offsets (`CONSOLE_ROW` each, the open row's detail added below it) in a buffer that grows
 * by doubling. When only rows were appended, only their offsets are written.
 */
function createOffsets() {
  let buf = new Float64Array(64);
  let n = -1;
  let at = -1;
  let extra = 0;
  let src: ConsoleRow[] | null = null;
  return (rows: ConsoleRow[], openAt: number, detail: number): Float64Array => {
    const e = openAt >= 0 ? detail : 0;
    const from = rows === src && openAt === at && e === extra && rows.length >= n ? n + 1 : 1;
    if (rows.length + 1 > buf.length) {
      const grown = new Float64Array(Math.max(buf.length * 2, rows.length + 1));
      grown.set(buf.subarray(0, Math.max(0, n + 1)));
      buf = grown;
    }
    buf[0] = 0;
    for (let i = from; i <= rows.length; i++) buf[i] = i * CONSOLE_ROW + (openAt >= 0 && i > openAt ? e : 0);
    src = rows;
    n = rows.length;
    at = openAt;
    extra = e;
    return buf.subarray(0, n + 1);
  };
}

function Hl(props: { text: string; q: string }): JSX.Element {
  const at = () => (props.q ? props.text.toLowerCase().indexOf(props.q.toLowerCase()) : -1);
  return (
    <Show when={at() >= 0} fallback={props.text}>
      {props.text.slice(0, at())}
      <span style={sx({ color: "var(--accent-match)", textDecoration: "underline", textUnderlineOffset: "2px" })}>
        {props.text.slice(at(), at() + props.q.length)}
      </span>
      {props.text.slice(at() + props.q.length)}
    </Show>
  );
}

export function Console(rawProps: ConsoleProps): JSX.Element {
  const props = mergeProps(
    {
      lines: [] as ConsoleLine[],
      collapse: true,
      defaultLevels: { debug: false, info: true, warn: true, error: true } as Partial<Record<ConsoleLevel, boolean>>,
    },
    rawProps,
  );
  const [lv, setLv] = createSignal(untrack(() => props.defaultLevels));
  const [q, setQ] = createSignal("");
  const [open, setOpen] = createSignal<number | null>(null);
  const [hov, setHov] = createSignal<number | null>(null);
  const [follow, setFollow] = createSignal(true);
  const [seen, setSeen] = createSignal(untrack(() => props.lines.length));
  const [detailH, setDetailH] = createSignal(0);
  let box: HTMLDivElement | undefined;
  let list: HTMLDivElement | undefined;

  const countLevels = createLevelCounts();
  const counts = createMemo(() => countLevels(props.lines));
  const keepRows = createConsoleRows();
  // An append extends the same array, so every change must notify.
  const rows = createMemo(() => keepRows(props.lines, lv(), q(), props.collapse), undefined, { equals: false });
  /** Index in `rows` of the open row, or -1: rows are in line order, so a binary search on `id`. */
  const openAt = createMemo(() => {
    const o = open();
    if (o == null) return -1;
    const rs = rows();
    let lo = 0;
    let hi = rs.length - 1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (rs[mid].id < o) lo = mid + 1;
      else if (rs[mid].id > o) hi = mid - 1;
      else return rs[mid].detail ? mid : -1;
    }
    return -1;
  });
  const keepOffsets = createOffsets();
  const offsets = createMemo(() => keepOffsets(rows(), openAt(), detailH()));
  const win = createVirtualWindow({ el: () => list, offsets });
  const slice = createMemo(() => rows().slice(win.start(), win.end()));

  // Upstream's layout effect: follow the tail on new rows while following. Deviation: the scroll
  // waits for the next animation frame, still before that frame paints, so a burst of appends
  // lays the log out and scrolls it once rather than once per line.
  let followFrame = 0;
  const stick = () => {
    followFrame = 0;
    if (!box || !follow()) return;
    box.scrollTop = box.scrollHeight;
    setSeen(props.lines.length);
    win.measure();
  };
  createEffect(
    on([rows, follow], () => {
      if (box && follow() && !followFrame) followFrame = requestAnimationFrame(stick);
    }),
  );
  onCleanup(() => cancelAnimationFrame(followFrame));
  const onScroll = () => {
    // A scroll to the tail is due this frame: a scroll event from before it (the browser
    // dispatches them at the start of the frame) must not turn following off.
    if (!box || followFrame) return;
    const atEnd = box.scrollHeight - box.scrollTop - box.clientHeight < 4;

    if (atEnd !== follow()) setFollow(atEnd);
    if (atEnd) setSeen(props.lines.length);
  };
  const fresh = () => (follow() ? 0 : Math.max(0, props.lines.length - seen()));

  /** The open detail's height (its 2px + 5px margins included); an estimate until it has layout. */
  const watchDetail = (pre: HTMLPreElement, text: string) => {
    const read = () => {
      const h = pre.offsetHeight;
      setDetailH(h > 0 ? h + 7 : text.split("\n").length * 15.5 + 14 + 7);
    };
    read();
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(read);
    ro?.observe(pre);
    onCleanup(() => ro?.disconnect());
  };

  return (
    <div
      style={sx({
        position: "relative",
        display: "flex",
        flexDirection: "column",
        height: props.height ? `${props.height}px` : "100%",
        minHeight: 0,
        fontFamily: "var(--font-sans)",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "5px",
          padding: "4px 6px 4px 9px",
          flexShrink: 0,
          borderBottom: "1px solid rgba(0,0,0,0.5)",
          boxShadow: "var(--rule-hi)",
        })}
      >
        <For each={LEVELS}>
          {(k) => (
            <FilterChip on={!!lv()[k]} onChange={(v) => setLv({ ...lv(), [k]: v })}>
              {k}
              {counts()[k] ? (
                <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "9px", marginLeft: "5px", opacity: 0.8 })}>
                  {counts()[k]}
                </span>
              ) : null}
            </FilterChip>
          )}
        </For>
        <span style={{ flex: "1" }} />
        <span style={{ width: "170px" }}>
          <SearchField value={q()} onChange={setQ} placeholder="Filter messages" />
        </span>
        <Key
          tone="ghost"
          size={19}
          pad="0"
          title="Clear console"
          disabled={!props.lines.length}
          onClick={props.onClear && (() => props.onClear?.())}
        >
          <Icon name="broom" size="var(--icon-key-sm)" />
        </Key>
      </div>
      <div
        ref={box}
        onScroll={onScroll}
        role="log"
        style={sx({ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "thin" })}
      >
        <Show when={!rows().length}>
          <div
            style={sx({
              height: "100%",
              minHeight: "70px",
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: "6px",
              color: "var(--ink-dim)",
              fontSize: "11px",
            })}
          >
            <span style={sx({ display: "flex", color: "var(--ink-empty)" })}>
              <Icon name="terminal-window" size="var(--icon-empty)" />
            </span>
            {props.lines.length ? "No messages match the filters" : "Console is empty"}
          </div>
        </Show>
        {/* Always mounted, so the window finds its scroller at mount even when the log starts empty. */}
        <div ref={list}>
          <div style={{ height: `${offsets()[win.start()]}px` }} />
          <For each={slice()}>
            {(r, local) => {
              const i = () => win.start() + local();
              const s = LV[r.level] || LV.info;
              const isOpen = () => open() === r.id && !!r.detail;
              const h = () => hov() === r.id;
              return (
                <div>
                  <div
                    onMouseEnter={() => setHov(r.id)}
                    onMouseLeave={() => setHov(null)}
                    onClick={() => {
                      if (r.detail) setOpen(isOpen() ? null : r.id);
                    }}
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      gap: "9px",
                      height: `${CONSOLE_ROW}px`,
                      padding: "0 9px",
                      cursor: r.detail ? "pointer" : "default",
                      background: h() ? "var(--row-hover)" : s.row || (i() % 2 ? "var(--row-zebra)" : "transparent"),
                    })}
                  >
                    <span
                      style={sx({
                        width: "8px",
                        flex: "none",
                        fontSize: "7px",
                        color: "var(--ink-body-2)",
                        display: "inline-block",
                        transform: isOpen() ? "none" : "rotate(-90deg)",
                        visibility: r.detail ? "visible" : "hidden",
                      })}
                    >
                      ▾
                    </span>
                    <span style={sx({ flex: "none", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-dim)" })}>
                      {r.t}
                    </span>
                    <span
                      style={sx({
                        flex: "none",
                        width: "34px",
                        fontFamily: "var(--font-mono)",
                        fontSize: "9px",
                        letterSpacing: "0.08em",
                        textTransform: "uppercase",
                        color: s.tag,
                      })}
                    >
                      {r.level}
                    </span>
                    <span
                      style={sx({
                        flex: 1,
                        minWidth: 0,
                        fontFamily: "var(--font-mono)",
                        fontSize: "10.5px",
                        color: s.msg,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      })}
                    >
                      <Hl text={r.msg} q={q()} />
                    </span>
                    {r.n > 1 ? (
                      <span
                        style={sx({
                          flex: "none",
                          padding: "0 5px",
                          borderRadius: "var(--radius-pill)",
                          background: "rgba(0,0,0,0.45)",
                          boxShadow: "var(--chip-inset-neutral)",
                          fontFamily: "var(--font-mono)",
                          fontSize: "9px",
                          color: "var(--ink-chip)",
                        })}
                      >
                        ×{r.n}
                      </span>
                    ) : null}
                    {r.source ? (
                      <span style={sx({ flex: "none", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-caption)" })}>
                        {r.source}
                      </span>
                    ) : null}
                  </div>
                  <Show when={isOpen()}>
                    <pre
                      ref={(el) => watchDetail(el, r.detail ?? "")}
                      style={sx({
                        margin: "2px 9px 5px 26px",
                        padding: "6px 8px",
                        borderRadius: "var(--radius)",
                        background: "var(--well)",
                        border: "1px solid var(--well-border)",
                        boxShadow: "var(--well-inset-row)",
                        fontFamily: "var(--font-mono)",
                        fontSize: "10px",
                        lineHeight: 1.55,
                        color: "var(--ink-glyph)",
                        whiteSpace: "pre-wrap",
                        userSelect: "text",
                      })}
                    >
                      {r.detail}
                    </pre>
                  </Show>
                </div>
              );
            }}
          </For>
          <div style={{ height: `${offsets()[rows().length] - offsets()[win.end()]}px` }} />
        </div>
      </div>
      <Show when={!follow()}>
        <span style={sx({ position: "absolute", right: "14px", bottom: "8px" })}>
          <Key tone={fresh() ? "accent" : "default"} pad="2px 8px" fontSize={10} onClick={() => setFollow(true)}>
            {fresh() ? `↓ ${fresh()} new` : "↓ latest"}
          </Key>
        </span>
      </Show>
    </div>
  );
}
