// Port of components/palette/HotkeySheet.jsx (Forge DS snapshot 1797569150-6948).
//
// Every shortcut on one sheet, grouped. Type to filter by name or key ("ctrl s"); hold a modifier to
// see only what it unlocks. Changed bindings get the settings dot; clashes get a warn mark.
//
// Scale: only the rows in view are mounted. The groups stand in balanced columns, as in upstream's
// CSS columns, but the columns are computed (foundation/columns.ts): which column a group is in
// comes from estimated heights alone, so it never changes while scrolling; where it starts, from
// the rows' measured heights as they become known. The browser's find-in-page only sees mounted
// rows; the sheet's own filter covers all of them.

import {
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  on,
  onCleanup,
  onMount,
  Show,
} from "solid-js";
import { watchTheme } from "../data/chartKit.ts";
import { balanceColumns, columnFit, createTextRuler, lineCount } from "../foundation/columns.ts";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
import { createMeasuredHeights, createViewport, OVERSCAN, rowAt } from "../foundation/virtual.ts";
import { Key } from "../keys/Key.tsx";
import { Keycap } from "../keys/Keycap.tsx";
import type { SettingsTab } from "../settings/SettingsPanel.tsx";

export interface HotkeyItem {
  /** Passed to onEdit; a setting key when built with fromSchema. */
  id?: string;
  label: string;
  /** ["Ctrl", "S"]. Empty or missing shows "unbound". */
  keys?: string[];
  /** Differs from default — shows the settings dot. */
  changed?: boolean;
  /** Tooltip. */
  hint?: string;
}

export interface HotkeyGroup {
  title: string;
  /** Right-hand tag on the group header, e.g. the Keymap page ("Tools"). */
  scope?: string;
  items: HotkeyItem[];
}

/** Every shortcut on one sheet: grouped columns, filter by name or key, hold a modifier to see what it unlocks, clashes flagged. */
export interface HotkeySheetProps {
  open?: boolean;
  groups?: HotkeyGroup[];
  onClose?: () => void;
  /** Row click → onEdit(id); footer "Edit Keymap…" → onEdit(null). Omit for a read-only sheet. */
  onEdit?: (id: string | null) => void;
  title?: string;
  width?: number;
  /** Position inside the nearest positioned ancestor instead of the window (previews). */
  inline?: boolean;
}

const MODS: Record<string, string> = {
  Ctrl: "Ctrl",
  Control: "Ctrl",
  Shift: "Shift",
  "⇧": "Shift",
  Alt: "Alt",
  Option: "Alt",
  "⌥": "Alt",
  Cmd: "Cmd",
  Meta: "Cmd",
  "⌘": "Cmd",
};
const EV_MOD: Record<string, string> = { Control: "Ctrl", Shift: "Shift", Alt: "Alt", Meta: "Cmd" };
const sig = (keys?: string[]) => {
  const k = (keys || []).map((x) => MODS[x] || String(x).toUpperCase());
  return k
    .filter((x) => MODS[x])
    .sort()
    .concat(k.filter((x) => !MODS[x]))
    .join("+");
};
const modsOf = (keys?: string[]) => new Set((keys || []).map((x) => MODS[x]).filter(Boolean));
const keyText = (it: HotkeyItem) => (it.keys || []).map((k) => (MODS[k] || k).toLowerCase()).join(" ");

function Hit(props: { text: string; q: string }): JSX.Element {
  const i = createMemo(() => (props.q ? props.text.toLowerCase().indexOf(props.q) : -1));
  return (
    <Show when={i() >= 0} fallback={props.text}>
      {props.text.slice(0, i())}
      <span style={sx({ color: "var(--accent-match)", fontWeight: 500 })}>
        {props.text.slice(i(), i() + props.q.length)}
      </span>
      {props.text.slice(i() + props.q.length)}
    </Show>
  );
}

const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" } as const;

const COLUMN = 208;
const COLUMN_GAP = 20;
/** What a row's label shares its line with: padding, the changed dot, two gaps, and a clash's mark with its gap. */
const ROW_CHROME = 4 + 5 + 6 + 6;
const CLASH_MARK = 6 + 6;
const MIN_KEYS = 44;

const ROW = {
  display: "flex",
  alignItems: "center",
  gap: "6px",
  minHeight: "var(--h-menu-row)",
  padding: "1px 2px",
  borderRadius: "var(--radius)",
} as const;
const LABEL = { flex: 1, minWidth: 0, fontSize: "var(--text-row)", textShadow: "var(--carve)", textWrap: "pretty" } as const;
const KEYS = sx({ flex: "none", minWidth: `${MIN_KEYS}px`, textAlign: "right" });

/** A group and the items of it the filter keeps. */
interface Block {
  group: HotkeyGroup;
  items: HotkeyItem[];
}

/** Where a block stands: rows[i] = top of its row i from the block's top, rows[0] = the header's height. */
interface Placed extends Block {
  left: number;
  top: number;
  rows: Float64Array;
}

/** What the estimates are made from, read off a hidden header and row. */
interface Metrics {
  width: number;
  head: number;
  row: number;
  line: number;
  labelFont: string | null;
  keysFont: string | null;
}

function HotkeySheetImpl(rawProps: HotkeySheetProps): JSX.Element {
  const props = mergeProps(
    { open: true, groups: [] as HotkeyGroup[], title: "Keyboard Shortcuts", width: 720, inline: false },
    rawProps,
  );
  const [q, setQ] = createSignal("");
  const [held, setHeld] = createSignal<string[]>([]);
  const [input, setInput] = createSignal<HTMLInputElement>();

  createEffect(
    on(
      () => props.open,
      (open) => {
        if (open) {
          setQ("");
          setHeld([]);
          input()?.focus();
        }
      },
    ),
  );
  createEffect(() => {
    if (!props.open) return;
    const sync = (e: KeyboardEvent) =>
      setHeld(
        ["Ctrl", "Shift", "Alt", "Cmd"].filter((m) =>
          m === "Ctrl" ? e.ctrlKey : m === "Shift" ? e.shiftKey : m === "Alt" ? e.altKey : e.metaKey,
        ),
      );
    const down = (e: KeyboardEvent) => {
      if (EV_MOD[e.key]) sync(e);
    };
    const up = (e: KeyboardEvent) => {
      if (EV_MOD[e.key]) sync(e);
    };
    const clear = () => setHeld([]);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", clear);
    onCleanup(() => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", clear);
    });
  });

  const clashes = createMemo(() => {
    const by = new Map<string, string[]>();
    for (const g of props.groups)
      for (const it of g.items) {
        if (!it.keys?.length) continue;
        const s = sig(it.keys);
        let l = by.get(s);
        if (!l) by.set(s, (l = []));
        l.push(it.label);
      }
    return by;
  });
  const Q = createMemo(() => q().trim().toLowerCase());
  // What the filter searches, lowered once per keymap instead of once per keystroke.
  const texts = createMemo(() =>
    props.groups.map((group) => ({
      group,
      title: (group.title || "").toLowerCase(),
      items: group.items.map((it) => {
        const keys = keyText(it);
        return [it.label.toLowerCase(), keys, keys.replace(/ /g, "+")];
      }),
    })),
  );
  const blocks = createMemo(() => {
    const query = Q();
    const out: Block[] = [];
    for (const t of texts()) {
      const items =
        !query || t.title.includes(query)
          ? t.group.items
          : t.group.items.filter((_, i) => t.items[i].some((x) => x.includes(query)));
      if (items.length) out.push({ group: t.group, items });
    }
    return out;
  });
  const total = createMemo(() => props.groups.reduce((a, g) => a + g.items.length, 0));
  const count = createMemo(() => blocks().reduce((a, b) => a + b.items.length, 0));
  const nClash = createMemo(() => [...clashes().values()].filter((v) => v.length > 1).length);
  const lit = (it: HotkeyItem) => {
    const h = held();
    if (!h.length) return true;
    const m = modsOf(it.keys);
    return h.every((x) => m.has(x)) && m.size === h.length;
  };
  const key = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      stopAtSurface(e);
      if (q()) setQ("");
      else props.onClose?.();
    }
  };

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
          padding: props.inline ? "28px 8px" : "8vh 8px",
          boxSizing: "border-box",
        })}
      >
        <div
          onMouseDown={stopAtSurface}
          onKeyDown={key}
          role="dialog"
          aria-label={props.title}
          style={sx({
            width: `${props.width}px`,
            maxWidth: "100%",
            maxHeight: "100%",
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
          <div
            style={sx({
              display: "flex",
              alignItems: "center",
              gap: "10px",
              padding: "8px 8px 8px 12px",
              borderBottom: "1px solid var(--rule)",
              boxShadow: "var(--rule-hi)",
            })}
          >
            <span
              style={sx({
                flex: "none",
                fontSize: "var(--text-menu)",
                fontWeight: 600,
                color: "var(--ink-emph)",
                textShadow: "var(--carve)",
              })}
            >
              {props.title}
            </span>
            <div
              style={sx({
                flex: 1,
                minWidth: 0,
                display: "flex",
                alignItems: "center",
                gap: "8px",
                padding: "4px 10px",
                borderRadius: "var(--radius-search)",
                background: "var(--well-focus)",
                border: "1px solid var(--accent)",
                boxShadow: "var(--well-focus-ring)",
              })}
            >
              <span style={sx({ fontSize: "12px", color: "var(--ink-muted)" })}>⌕</span>
              <input
                ref={setInput}
                value={q()}
                placeholder="Filter by name or key — e.g. ctrl s"
                onInput={(e) => setQ(e.currentTarget.value)}
                spellcheck={false}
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
              <span style={sx({ ...mono, color: "var(--ink-dim)" })}>{Q() ? `${count()} / ${total()}` : total()}</span>
            </div>
            {props.onClose ? (
              <Key tone="ghost" size={20} pad="0" fontSize={11} title="Close" onClick={() => props.onClose?.()}>
                ×
              </Key>
            ) : null}
          </div>
          <div
            style={sx({
              position: "relative",
              flex: 1,
              minHeight: 0,
              overflowY: "auto",
              scrollbarWidth: "thin",
              padding: "6px 12px 12px",
            })}
          >
            <Show when={held().length}>
              <div
                style={sx({
                  position: "sticky",
                  top: 0,
                  zIndex: 1,
                  display: "flex",
                  justifyContent: "center",
                  padding: "2px 0 6px",
                })}
              >
                <span
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "6px",
                    padding: "3px 8px",
                    borderRadius: "var(--radius)",
                    background: "var(--surface-status-opaque)",
                    border: "1px solid var(--rule)",
                    ...mono,
                    color: "var(--ink-muted)",
                  })}
                >
                  holding <Keycap keys={held()} context="idle" />
                </span>
              </div>
            </Show>
            <Show when={!count()}>
              <div
                style={sx({
                  padding: "28px 12px",
                  display: "flex",
                  flexDirection: "column",
                  alignItems: "center",
                  gap: "6px",
                })}
              >
                <span style={sx({ fontSize: "20px", color: "var(--ink-empty)" })}>⌨</span>
                <span style={sx({ fontSize: "11px", color: "var(--ink-dim)" })}>No shortcuts match “{q().trim()}”</span>
              </div>
            </Show>
            <Columns />
          </div>
          <div
            style={sx({
              display: "flex",
              alignItems: "center",
              gap: "12px",
              padding: "5px 10px",
              background: "var(--surface-status-opaque)",
              borderTop: "1px solid var(--rule)",
              ...mono,
              color: "var(--ink-muted)",
            })}
          >
            <Show when={nClash()}>
              <span style={sx({ color: "var(--warn-meta)" })}>
                ! {nClash()} {nClash() === 1 ? "clash" : "clashes"}
              </span>
            </Show>
            <span style={sx({ display: "flex", gap: "5px", alignItems: "center" })}>
              <Keycap keys={["Ctrl"]} />
              <Keycap keys={["⇧"]} />
              <Keycap keys={["Alt"]} />
              hold to filter
            </span>
            <span style={sx({ display: "flex", gap: "5px", alignItems: "center" })}>
              <Keycap keys={["esc"]} />
              {q() ? "clear" : "close"}
            </span>
            {props.onEdit ? (
              <span style={sx({ marginLeft: "auto" })}>
                <Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => props.onEdit?.(null)}>
                  Edit Keymap…
                </Key>
              </span>
            ) : null}
          </div>
        </div>
      </div>
    </Show>
  );

  function Columns(): JSX.Element {
    let box: HTMLDivElement | undefined;
    let probe: HTMLDivElement | undefined;
    const viewport = createViewport({ el: () => box });
    const heights = createMeasuredHeights<HotkeyItem | HotkeyGroup>();

    // Read before anything is placed, so the first frame already has the right columns.
    const [metrics, setMetrics] = createSignal<Metrics>();
    const read = () => {
      if (!box || !probe) return;
      const [head, row] = [...probe.children].map((c) => c.getBoundingClientRect().height);
      const label = probe.querySelector("[data-probe-label]") as HTMLElement;
      const laidOut = row > 0;
      const next: Metrics = {
        // Without layout (jsdom, a `display: none` subtree): the sheet's default sizes.
        width: box.clientWidth || props.width - 26,
        head: laidOut ? head : 30,
        row: laidOut ? row : 24,
        line: laidOut ? label.getBoundingClientRect().height : 14,
        labelFont: laidOut ? getComputedStyle(label).font : null,
        keysFont: laidOut ? getComputedStyle(probe.querySelector("[data-probe-keys] span") as HTMLElement).font : null,
      };
      const was = metrics();
      if (was && (Object.keys(next) as (keyof Metrics)[]).every((k) => was[k] === next[k])) return;
      setMetrics(next);
      heights.forgetUnmounted();
    };
    onMount(() => {
      read();
      const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(read);
      ro?.observe(box as HTMLElement);
      ro?.observe(probe as HTMLElement);
      const unwatch = watchTheme(box as HTMLElement, read);
      onCleanup(() => {
        ro?.disconnect();
        unwatch();
      });
    });

    // Each row's estimate, made when first asked for and kept while the keymap and metrics stand.
    const estimates = createMemo(() => {
      const m = metrics();
      if (!m) return undefined;
      const by = clashes();
      const columns = columnFit(m.width, COLUMN, COLUMN_GAP);
      const label = createTextRuler(m.labelFont);
      const keys = createTextRuler(m.keysFont);
      const known = new Map<HotkeyItem, number>();
      return {
        columns,
        head: m.head,
        row(it: HotkeyItem): number {
          let h = known.get(it);
          if (h === undefined) {
            const clash = it.keys?.length && (by.get(sig(it.keys))?.length ?? 0) > 1 ? CLASH_MARK : 0;
            const right = Math.max(MIN_KEYS, keys(it.keys?.length ? it.keys.join(" ") : "unbound"));
            const lines = lineCount(it.label, columns.width - ROW_CHROME - clash - right, label);
            h = Math.max(m.row, lines * m.line + 2);
            known.set(it, h);
          }
          return h;
        },
      };
    });
    const columnOf = createMemo(() => {
      const est = estimates();
      if (!est) return new Int32Array(0);
      const tall = blocks().map((b) => b.items.reduce((a, it) => a + est.row(it), est.head));
      return balanceColumns(tall, est.columns.count);
    });
    const layout = createMemo(() => {
      const est = estimates();
      const placed = new Map<HotkeyGroup, Placed>();
      if (!est) return { placed, height: 0, width: 0 };
      heights.version();
      const cols = columnOf();
      const ends = new Float64Array(est.columns.count);
      blocks().forEach((b, i) => {
        const col = cols[i];
        const rows = new Float64Array(b.items.length + 1);
        rows[0] = heights.get(b.group) ?? est.head;
        b.items.forEach((it, j) => {
          rows[j + 1] = rows[j] + (heights.get(it) ?? est.row(it));
        });
        placed.set(b.group, { ...b, left: col * (est.columns.width + COLUMN_GAP), top: ends[col], rows });
        ends[col] += rows[b.items.length];
      });
      return { placed, height: Math.max(0, ...ends), width: est.columns.width };
    });
    const mounted = createMemo(() => {
      const top = viewport.view().top - OVERSCAN;
      const bottom = viewport.view().bottom + OVERSCAN;
      return [...layout().placed.values()]
        .filter((p) => p.top < bottom && p.top + p.rows[p.items.length] > top)
        .map((p) => p.group);
    });

    return (
      <div ref={box} style={sx({ position: "relative", height: `${layout().height}px` })}>
        <div
          ref={probe}
          aria-hidden="true"
          style={sx({ position: "absolute", top: 0, left: 0, width: `${COLUMN}px`, visibility: "hidden", pointerEvents: "none" })}
        >
          <Head title={"\u00a0"} />
          <div style={sx(ROW)}>
            <span data-probe-label style={sx(LABEL)}>
              {"\u00a0"}
            </span>
            <span data-probe-keys style={KEYS}>
              <Keycap variant="flat" keys={["\u00a0"]} />
            </span>
          </div>
        </div>
        <For each={mounted()}>
          {(g) => {
            const at = createMemo((was?: Placed) => layout().placed.get(g) ?? was) as () => Placed;
            const start = createMemo(() => rowAt(at().rows, viewport.view().top - OVERSCAN - at().top));
            const end = createMemo(() => rowAt(at().rows, viewport.view().bottom + OVERSCAN - at().top) + 1);
            const items = createMemo(() => at().items.slice(start(), end()));
            return (
              <div
                data-hotkey-group
                style={sx({
                  position: "absolute",
                  left: `${at().left}px`,
                  top: `${at().top}px`,
                  width: `${layout().width}px`,
                })}
              >
                <Head ref={(el) => heights.observe(el, g)} title={g.title} scope={g.scope} />
                <div role="list" aria-label={g.title} style={sx({ paddingTop: `${at().rows[start()] - at().rows[0]}px` })}>
                  <For each={items()}>
                    {(it, i) => (
                      <Row
                        it={it}
                        ref={(el) => heights.observe(el, it)}
                        index={start() + i()}
                        count={at().items.length}
                      />
                    )}
                  </For>
                </div>
              </div>
            );
          }}
        </For>
      </div>
    );
  }

  function Head(hp: { title: string; scope?: string; ref?: (el: HTMLElement) => void }): JSX.Element {
    return (
      // flow-root, so the margin under the rule is part of the height measured.
      <div ref={hp.ref} style={sx({ display: "flow-root", paddingTop: "8px" })}>
        <div
          style={sx({
            display: "flex",
            alignItems: "baseline",
            gap: "6px",
            padding: "0 2px 4px",
            borderBottom: "1px solid var(--rule)",
            marginBottom: "3px",
          })}
        >
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-caption)",
              letterSpacing: "var(--track-caption)",
              textTransform: "uppercase",
              color: "var(--ink-label)",
            })}
          >
            {hp.title}
          </span>
          {hp.scope ? <span style={sx({ marginLeft: "auto", ...mono, color: "var(--ink-dim)" })}>{hp.scope}</span> : null}
        </div>
      </div>
    );
  }

  function Row(rp: { it: HotkeyItem; index: number; count: number; ref: (el: HTMLElement) => void }): JSX.Element {
    const it = rp.it;
    const [hov, setHov] = createSignal(false);
    const on = createMemo(() => lit(it));
    const others = () => {
      if (!it.keys?.length) return null;
      const l = clashes().get(sig(it.keys)) ?? [];
      return l.length > 1 ? l.filter((x) => x !== it.label) : null;
    };
    const title = () =>
      [it.hint, others() ? `Also bound to: ${(others() ?? []).join(", ")}` : null].filter(Boolean).join("\n") ||
      undefined;
    return (
      <div
        ref={rp.ref}
        data-hotkey-row
        role="listitem"
        aria-setsize={rp.count}
        aria-posinset={rp.index + 1}
        title={title()}
        onClick={() => props.onEdit?.(it.id || it.label)}
        onMouseEnter={() => setHov(true)}
        onMouseLeave={() => setHov(false)}
        style={sx({
          ...ROW,
          cursor: props.onEdit ? "pointer" : "default",
          background: props.onEdit && hov() ? "var(--row-hover, rgba(255,255,255,0.05))" : undefined,
          opacity: on() ? 1 : 0.3,
          transition: "opacity 80ms",
        })}
      >
        <span style={sx({ flex: "none", width: "5px", display: "flex", justifyContent: "center" })}>
          {it.changed ? (
            <span
              title="Changed from default"
              style={sx({
                width: "5px",
                height: "5px",
                borderRadius: "3px",
                background: "var(--accent-dirty)",
                boxShadow: "0 0 5px var(--accent-glow)",
              })}
            />
          ) : null}
        </span>
        <span
          style={sx({
            ...LABEL,
            color: it.changed ? "var(--ink-emph)" : "var(--ink-menu)",
          })}
        >
          <Hit text={it.label} q={Q()} />
        </span>
        <Show when={others()}>
          <span style={sx({ flex: "none", ...mono, fontWeight: 600, color: "var(--warn-meta)" })}>!</span>
        </Show>
        <span style={KEYS}>
          {it.keys?.length ? (
            <Keycap variant="flat" keys={it.keys} />
          ) : (
            <span style={sx({ ...mono, color: "var(--ink-dim)" })}>unbound</span>
          )}
        </span>
      </div>
    );
  }
}

// Build groups from a SettingsPanel schema: one group per section of keybind settings, scoped by page.
// biome-ignore lint/suspicious/noExplicitAny: values are keyed by Setting.key and typed by Setting.type.
function fromSchema(schema: SettingsTab[] | null | undefined, values: Record<string, any> = {}): HotkeyGroup[] {
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const out: HotkeyGroup[] = [];
  for (const tab of schema || [])
    for (const page of tab.pages || [])
      for (const sec of page.sections || []) {
        const items = (sec.settings || [])
          .filter((s) => s.type === "keybind")
          .map((s) => {
            const v = values[s.key] === undefined ? s.default : values[s.key];
            return { id: s.key, label: s.label, keys: v, changed: !same(v, s.default), hint: s.description };
          });
        if (items.length) out.push({ title: sec.title || page.label, scope: page.label, items });
      }
  return out;
}

export const HotkeySheet = Object.assign(HotkeySheetImpl, {
  /** Groups from a SettingsPanel schema + values: one group per section of keybind settings. */
  fromSchema,
});
