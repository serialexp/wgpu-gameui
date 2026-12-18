// Port of components/chrome/Console.jsx (Forge DS snapshot 1797569150-6948).
//
// Log body for a bottom dock. Consecutive identical lines collapse into one with a ×n count.
// Follows the tail while scrolled to the bottom; scrolling up pauses and shows a "↓ n new" key.
// lines = [{ t, level: "debug"|"info"|"warn"|"error", msg, source?, detail? }]
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"). Rows are upstream's fixed 19px;
// the one open row adds its detail's measured height. Only the rows in view of the log's scroller,
// plus the overscan, are mounted, so a 10 000-line log costs one pass over the lines per change
// (filter, collapse, counts) and a screenful of rows.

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

/** The rows a log shows: level and text filters, then consecutive identical lines collapsed. One pass. */
export function consoleRows(
  lines: readonly ConsoleLine[],
  levels: Partial<Record<ConsoleLevel, boolean>>,
  q: string,
  collapse: boolean,
): ConsoleRow[] {
  const out: ConsoleRow[] = [];
  const ql = q.toLowerCase();
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (!levels[l.level]) continue;
    if (q && !`${l.msg} ${l.source || ""}`.toLowerCase().includes(ql)) continue;
    const prev = out[out.length - 1];
    if (collapse && prev && prev.level === l.level && prev.msg === l.msg && prev.source === l.source) {
      prev.n++;
      prev.t = l.t;
      prev.last = i;
      continue;
    }
    out.push({ ...l, n: 1, id: i, last: i });
  }
  return out;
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

  const counts = createMemo(() => {
    const c: Record<ConsoleLevel, number> = { debug: 0, info: 0, warn: 0, error: 0 };
    for (const l of props.lines) c[l.level] = (c[l.level] || 0) + 1;
    return c;
  });
  const rows = createMemo(() => consoleRows(props.lines, lv(), q(), props.collapse));
  /** Index in `rows` of the open row, or -1. */
  const openAt = createMemo(() => {
    const o = open();
    if (o == null) return -1;
    return rows().findIndex((r) => r.id === o && !!r.detail);
  });
  const offsets = createMemo(() => {
    const rs = rows();
    const at = openAt();
    const extra = at >= 0 ? detailH() : 0;
    const off = new Float64Array(rs.length + 1);
    for (let i = 1; i <= rs.length; i++) off[i] = i * CONSOLE_ROW + (at >= 0 && i > at ? extra : 0);
    return off;
  });
  const win = createVirtualWindow({ el: () => list, offsets });
  const slice = createMemo(() => rows().slice(win.start(), win.end()));

  // Upstream's layout effect: follow the tail on new rows while following.
  createEffect(
    on([rows, follow], () => {
      if (!box || !follow()) return;
      box.scrollTop = box.scrollHeight;
      setSeen(props.lines.length);
      win.measure();
    }),
  );
  const onScroll = () => {
    if (!box) return;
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
