// Port of components/palette/CommandPalette.jsx (Forge DS snapshot 1797569150-6948).
//
// Every action, one keystroke away. Opens centred near the top of the window; typing filters,
// ↑/↓ move (skipping disabled), ↵ runs, Esc clears the query, then closes. No dim, no animation.
//
// Deviations:
// - The list is windowed (foundation/virtual.ts): an app's command set is unbounded, and a palette
//   that mounts every row stalls on open at a few thousand. Rows are the group headers and the
//   commands, flattened; the header height is read from a mounted header, the row height from
//   `--h-menu-row`. Every header has upstream's first-header padding (5px 8px 3px) and the later
//   ones a 4px top margin, which looks the same as upstream's 9px top padding.
// - Keyboard moves scroll the active row into view with `scrollToIndex`; moving onto the first
//   item of a group also reveals that group's header (upstream scrolls 22px above any row).

import {
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  on,
  Show,
} from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow } from "../foundation/virtual.ts";
import { Icon, renderGlyph } from "../keys/Icon.tsx";
import { Keycap } from "../keys/Keycap.tsx";

export interface PaletteCommand {
  id: string;
  /** Title Case, ellipsis if it opens a dialog: "Export Package…" */
  label: string;
  /** Section when the query is empty; right-hand tag when filtering. */
  group?: string;
  glyph?: string;
  /** Shortcut, shown as a flat Keycap: ["Ctrl", "S"] */
  keys?: string[];
  /** One-line description shown in the footer while the row is active. */
  hint?: string;
  /** Extra match terms that aren't in the label. */
  keywords?: string[];
  disabled?: boolean;
  /** Tooltip on a disabled row. */
  reason?: string;
}

/** ⌘K / Ctrl+Shift+P command palette — fuzzy search over every action, keyboard-first. */
export interface CommandPaletteProps {
  open?: boolean;
  commands?: PaletteCommand[];
  /** Command ids shown first under "recent" when the query is empty. */
  recent?: string[];
  onRun?: (id: string) => void;
  onClose?: () => void;
  placeholder?: string;
  width?: number;
  /** Position inside the nearest positioned ancestor instead of the window (previews). */
  inline?: boolean;
}

// Fuzzy match: contiguous substring beats scattered letters; word starts beat mid-word.
export function paletteMatch(c: PaletteCommand, q: string): { score: number; hits: number[] } | null {
  if (!q) return { score: 0, hits: [] };
  const L = c.label.toLowerCase();
  const Q = q.toLowerCase().trim();
  if (!Q) return { score: 0, hits: [] };
  const at = L.indexOf(Q);
  if (at >= 0) {
    const start = at === 0 || /[\s_\-./]/.test(L[at - 1]);
    return {
      score: 1000 + (start ? 200 : 0) - at * 2 - L.length * 0.1,
      hits: Array.from({ length: Q.length }, (_, i) => at + i),
    };
  }
  const hits: number[] = [];
  let j = 0;
  let starts = 0;
  for (let i = 0; i < L.length && j < Q.length; i++) {
    if (L[i] === Q[j]) {
      hits.push(i);
      if (i === 0 || /[\s_\-./]/.test(L[i - 1])) starts++;
      j++;
    }
  }
  if (j === Q.length) return { score: 500 + starts * 30 - (hits[hits.length - 1] - hits[0]) * 4 - L.length * 0.1, hits };
  if (c.keywords?.some((k) => k.toLowerCase().includes(Q))) return { score: 100, hits: [] };
  return null;
}

function Label(props: { text: string; hits: number[]; active: boolean }): JSX.Element {
  const parts = createMemo(() => {
    if (!props.hits.length) return null;
    const set = new Set(props.hits);
    return Array.from(props.text).map((ch, i) => ({ ch, hit: set.has(i) }));
  });
  return (
    <Show when={parts()} fallback={props.text}>
      {(ps) => (
        <For each={ps()}>
          {(p) =>
            p.hit ? (
              <span
                style={sx(
                  props.active
                    ? { fontWeight: 600, textDecoration: "underline", textUnderlineOffset: "2px" }
                    : { color: "var(--accent-match)", fontWeight: 500 },
                )}
              >
                {p.ch}
              </span>
            ) : (
              p.ch
            )
          }
        </For>
      )}
    </Show>
  );
}

interface Entry {
  c: PaletteCommand;
  hits: number[];
}
type Row = { head: string; first: boolean } | { entry: Entry };

/** A group header's top margin when it isn't the first (upstream's 9px − 5px top padding). */
const HEAD_GAP = 4;

export function CommandPalette(rawProps: CommandPaletteProps): JSX.Element {
  const props = mergeProps(
    {
      open: true,
      commands: [] as PaletteCommand[],
      recent: [] as string[],
      placeholder: "Type a command…",
      width: 460,
      inline: false,
    },
    rawProps,
  );
  const [q, setQ] = createSignal("");
  const [active, setActive] = createSignal<string | null>(null);
  const [hov, setHov] = createSignal(false);
  const [input, setInput] = createSignal<HTMLInputElement>();

  const sections = createMemo((): { title: string | null; items: Entry[] }[] => {
    if (q().trim()) {
      const query = q();
      const items = props.commands
        .map((c) => ({ c, m: paletteMatch(c, query) }))
        .filter((x): x is { c: PaletteCommand; m: { score: number; hits: number[] } } => !!x.m)
        .sort((a, b) => b.m.score - a.m.score)
        .map((x) => ({ c: x.c, hits: x.m.hits }));
      return [{ title: null, items }];
    }
    const byId = new Map(props.commands.map((c) => [c.id, c]));
    const rec = props.recent.map((id) => byId.get(id)).filter((c): c is PaletteCommand => !!c);
    const recSet = new Set(rec);
    const out: { title: string | null; items: Entry[] }[] = rec.length
      ? [{ title: "recent", items: rec.map((c) => ({ c, hits: [] })) }]
      : [];
    const groups = new Map<string, Entry[]>();
    for (const c of props.commands) {
      if (recSet.has(c)) continue;
      const g = c.group || "commands";
      let s = groups.get(g);
      if (!s) groups.set(g, (s = []));
      s.push({ c, hits: [] });
    }
    for (const [title, items] of groups) out.push({ title, items });
    return out;
  });
  const flat = createMemo(() => sections().flatMap((s) => s.items));
  const enabled = createMemo(() => flat().filter((e) => !e.c.disabled));
  const rows = createMemo(() => {
    const out: Row[] = [];
    sections().forEach((s, si) => {
      if (s.title) out.push({ head: s.title, first: si === 0 });
      for (const e of s.items) out.push({ entry: e });
    });
    return out;
  });
  /** Command id → row index (headers included). Its insertion order is the listing order. */
  const rowOf = createMemo(() => {
    const m = new Map<string, number>();
    rows().forEach((r, i) => {
      if ("entry" in r) m.set(r.entry.c.id, i);
    });
    return m;
  });

  createEffect(
    on([q, () => props.open], () => {
      const e = enabled()[0];
      setActive(e ? e.c.id : null);
    }),
  );
  createEffect(
    on(
      () => props.open,
      (open) => {
        if (open) {
          setQ("");
          input()?.focus();
        }
      },
    ),
  );

  const run = (id: string | null) => {
    const e = flat().find((x) => x.c.id === id);
    if (!e || e.c.disabled) return;
    props.onRun?.(e.c.id);
    props.onClose?.();
  };
  const step = (d: number) => {
    const en = enabled();
    const i = en.findIndex((e) => e.c.id === active());
    const n = en[Math.max(0, Math.min(en.length - 1, i + d))];
    if (n) {
      setHov(false);
      setActive(n.c.id);
    }
  };
  const key = (e: KeyboardEvent) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      step(1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      step(-1);
    } else if (e.key === "PageDown") {
      e.preventDefault();
      step(8);
    } else if (e.key === "PageUp") {
      e.preventDefault();
      step(-8);
    } else if (e.key === "Enter") {
      e.preventDefault();
      run(active());
    } else if (e.key === "Escape") {
      e.preventDefault();
      if (q()) setQ("");
      else props.onClose?.();
    }
  };
  const cur = createMemo(() => flat().find((e) => e.c.id === active()));

  return (
    <Show when={props.open}>
      <div
        onMouseDown={() => props.onClose?.()}
        style={sx({
          position: props.inline ? "absolute" : "fixed",
          inset: 0,
          zIndex: "var(--z-sheet)",
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          paddingTop: props.inline ? "36px" : "12vh",
          boxSizing: "border-box",
        })}
      >
        <div
          onMouseDown={stopAtSurface}
          role="dialog"
          aria-label="Command palette"
          style={sx({
            width: `${props.width}px`,
            maxWidth: "calc(100% - 16px)",
            display: "flex",
            flexDirection: "column",
            overflow: "hidden",
            borderRadius: "var(--radius-panel)",
            background: "var(--surface-sheet)",
            backdropFilter: "var(--blur-sheet)",
            border: "1px solid var(--edge-sheet)",
            boxShadow: "var(--shadow-sheet)",
          })}
        >
          <div style={sx({ padding: "8px", borderBottom: "1px solid var(--rule)", boxShadow: "var(--rule-hi)" })}>
            <div
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "8px",
                padding: "5px 10px",
                borderRadius: "var(--radius-search)",
                background: "var(--well-focus)",
                border: "1px solid var(--accent)",
                boxShadow: "var(--well-focus-ring)",
              })}
            >
              <span style={sx({ display: "flex", color: "var(--ink-muted)" })}>
                <Icon name="magnifying-glass" size="var(--icon-key)" />
              </span>
              <input
                ref={setInput}
                value={q()}
                placeholder={props.placeholder}
                onInput={(e) => setQ(e.currentTarget.value)}
                onKeyDown={key}
                spellcheck={false}
                role="combobox"
                aria-expanded="true"
                aria-controls="cp-listbox"
                aria-activedescendant={active() ? `cp-${active()}` : undefined}
                style={sx({
                  flex: 1,
                  minWidth: 0,
                  background: "transparent",
                  border: "none",
                  outline: "none",
                  fontFamily: "var(--font-sans)",
                  fontSize: "var(--text-body)",
                  color: "var(--ink-value)",
                })}
              />
              <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-dim)" })}>
                {enabled().length}
              </span>
            </div>
          </div>
          <Show
            when={flat().length}
            fallback={
              <div style={sx({ padding: "var(--pad-sheet)" })}>
                <div
                  style={sx({
                    padding: "22px 12px",
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    gap: "6px",
                  })}
                >
                  <span style={sx({ display: "flex", color: "var(--ink-empty)" })}>
                    <Icon name="magnifying-glass" size="var(--icon-empty)" />
                  </span>
                  <span style={sx({ fontSize: "11px", color: "var(--ink-dim)" })}>No commands match “{q().trim()}”</span>
                </div>
              </div>
            }
          >
            <Rows
              rows={rows()}
              rowOf={rowOf()}
              active={active()}
              hov={hov()}
              query={q().trim()}
              onHover={(id) => {
                if (active() !== id) {
                  setHov(true);
                  setActive(id);
                }
              }}
              onRun={run}
            />
          </Show>
          <div
            style={sx({
              display: "flex",
              alignItems: "center",
              gap: "12px",
              padding: "5px 10px",
              background: "var(--surface-status-opaque)",
              borderTop: "1px solid var(--rule)",
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-meta)",
              color: "var(--ink-muted)",
            })}
          >
            <span
              style={sx({
                flex: 1,
                minWidth: 0,
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
                fontFamily: "var(--font-sans)",
                fontSize: "var(--text-row)",
                color: "var(--ink-body-2)",
              })}
            >
              {cur()?.c.hint ?? ""}
            </span>
            <span style={sx({ display: "flex", gap: "5px", alignItems: "center" })}>
              <Keycap keys={["↑", "↓"]} />
              move
            </span>
            <span style={sx({ display: "flex", gap: "5px", alignItems: "center" })}>
              <Keycap keys={["↵"]} />
              run
            </span>
            <span style={sx({ display: "flex", gap: "5px", alignItems: "center" })}>
              <Keycap keys={["esc"]} />
              {q() ? "clear" : "close"}
            </span>
          </div>
        </div>
      </div>
    </Show>
  );
}

// The windowed listbox: header and command rows between two spacers (see the header).
function Rows(props: {
  rows: Row[];
  rowOf: Map<string, number>;
  active: string | null;
  hov: boolean;
  query: string;
  onHover: (id: string) => void;
  onRun: (id: string) => void;
}): JSX.Element {
  const [inner, setInner] = createSignal<HTMLDivElement>();
  const rowH = createRowHeight(inner, 22);
  const headH = createRowHeight(inner, 22, "[data-vhead]");
  const offsets = createMemo(() => {
    const rs = props.rows;
    const o = new Float64Array(rs.length + 1);
    const ih = rowH();
    const hh = headH();
    for (let i = 0; i < rs.length; i++) {
      const r = rs[i];
      o[i + 1] = o[i] + ("head" in r ? hh + (r.first ? 0 : HEAD_GAP) : ih);
    }
    return o;
  });
  const win = createVirtualWindow({ el: inner, offsets });
  // Headers before each row, so a command's aria-posinset counts commands only.
  const heads = createMemo(() => {
    const h = new Uint32Array(props.rows.length + 1);
    props.rows.forEach((r, i) => {
      h[i + 1] = h[i] + ("head" in r ? 1 : 0);
    });
    return h;
  });
  const headsBefore = (i: number) => heads()[i];
  const mounted = createMemo(() => props.rows.slice(win.start(), win.end()));

  // Keep the active row in view when the keyboard moves it (not when the pointer does).
  createEffect(
    on(
      () => props.active,
      (id) => {
        if (id == null || props.hov) return;
        const i = props.rowOf.get(id);
        if (i == null) return;
        const above = props.rows[i - 1];
        if (above && "head" in above) win.scrollToIndex(i - 1);
        win.scrollToIndex(i);
      },
    ),
  );

  return (
    <div
      id="cp-listbox"
      role="listbox"
      style={sx({
        position: "relative",
        maxHeight: "308px",
        overflowY: "auto",
        scrollbarWidth: "thin",
        padding: "var(--pad-sheet)",
      })}
    >
      <div ref={setInner} role="presentation">
        <div style={sx({ height: `${offsets()[win.start()]}px` })} />
        <For each={mounted()}>
          {(r) => {
            if ("head" in r)
              return (
                <div
                  data-vhead
                  style={sx({
                    padding: "5px 8px 3px",
                    marginTop: r.first ? undefined : `${HEAD_GAP}px`,
                    fontFamily: "var(--font-mono)",
                    fontSize: "var(--text-caption)",
                    letterSpacing: "var(--track-caption)",
                    textTransform: "uppercase",
                    color: "var(--ink-label)",
                  })}
                >
                  {r.head}
                </div>
              );
            const c = r.entry.c;
            const off = !!c.disabled;
            const a = () => c.id === props.active && !off;
            return (
              <div
                data-vrow
                id={`cp-${c.id}`}
                data-cp-id={c.id}
                role="option"
                aria-selected={a()}
                aria-disabled={off || undefined}
                aria-setsize={props.rowOf.size}
                aria-posinset={(props.rowOf.get(c.id) ?? 0) + 1 - headsBefore(props.rowOf.get(c.id) ?? 0)}
                title={off && c.reason ? c.reason : undefined}
                onMouseMove={() => {
                  if (!off) props.onHover(c.id);
                }}
                onClick={() => props.onRun(c.id)}
                style={sx({
                  display: "flex",
                  alignItems: "center",
                  gap: "8px",
                  height: "var(--h-menu-row)",
                  padding: "0 8px",
                  borderRadius: "var(--radius)",
                  cursor: "default",
                  userSelect: "none",
                  background: a() ? "var(--accent)" : "transparent",
                  boxShadow: a() ? "var(--row-hover-inset)" : "none",
                })}
              >
                <span
                  style={sx({
                    width: "12px",
                    flex: "none",
                    textAlign: "center",
                    fontSize: "10.5px",
                    color: off ? "var(--ink-disabled-glyph)" : a() ? "var(--ink-on-accent-2)" : "var(--ink-muted)",
                  })}
                >
                  {renderGlyph(c.glyph || "")}
                </span>
                <span
                  style={sx({
                    flex: 1,
                    minWidth: 0,
                    whiteSpace: "nowrap",
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    fontSize: "var(--text-menu)",
                    color: off ? "var(--ink-disabled)" : a() ? "var(--ink-on-accent)" : "var(--ink-menu)",
                    textShadow: a() ? "none" : "var(--carve)",
                  })}
                >
                  <Label text={c.label} hits={off ? [] : r.entry.hits} active={a()} />
                </span>
                {props.query && c.group ? (
                  <span
                    style={sx({
                      flex: "none",
                      fontFamily: "var(--font-mono)",
                      fontSize: "var(--text-meta)",
                      color: off ? "var(--ink-disabled-key)" : a() ? "var(--ink-on-accent-2)" : "var(--ink-dim)",
                    })}
                  >
                    {c.group}
                  </span>
                ) : null}
                {c.keys ? (
                  <span style={sx({ flex: "none", minWidth: "44px", textAlign: "right" })}>
                    <Keycap variant="flat" keys={c.keys} context={off ? "disabled" : a() ? "accent" : "idle"} />
                  </span>
                ) : null}
              </div>
            );
          }}
        </For>
        <div style={sx({ height: `${offsets()[props.rows.length] - offsets()[win.end()]}px` })} />
      </div>
    </div>
  );
}
