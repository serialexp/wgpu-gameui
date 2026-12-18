// Port of components/palette/HotkeySheet.jsx (Forge DS snapshot 1797569150-6948).
//
// Every shortcut on one sheet, grouped. Type to filter by name or key ("ctrl s"); hold a modifier to
// see only what it unlocks. Changed bindings get the settings dot; clashes get a warn mark.
//
// Scale: every row is mounted, in CSS columns (a windowed list cannot flow into columns). A keymap
// is the app's own and runs to hundreds of bindings; the budget is 2 000 rows. Rows are built once
// per `groups` value: filtering hides rows and groups instead of rebuilding them, so a keystroke
// touches only each row's visibility and highlight.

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
} from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { sx } from "../foundation/sx.ts";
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
  const matches = (g: HotkeyGroup, it: HotkeyItem, query: string) =>
    !query ||
    it.label.toLowerCase().includes(query) ||
    keyText(it).includes(query) ||
    keyText(it).replace(/ /g, "+").includes(query) ||
    (g.title || "").toLowerCase().includes(query);
  // The rows the filter keeps; rows are never rebuilt for it (see the header).
  const shown = createMemo(() => {
    const query = Q();
    const set = new Set<HotkeyItem>();
    for (const g of props.groups) for (const it of g.items) if (matches(g, it, query)) set.add(it);
    return set;
  });
  const total = () => props.groups.reduce((a, g) => a + g.items.length, 0);
  const count = () => shown().size;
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
            <div style={sx({ columnWidth: "208px", columnGap: "20px", display: count() ? undefined : "none" })}>
              <For each={props.groups}>
                {(g) => {
                  const any = createMemo(() => g.items.some((it) => shown().has(it)));
                  return (
                    <div
                      data-hotkey-group
                      style={sx({ breakInside: "avoid", paddingTop: "8px", display: any() ? undefined : "none" })}
                    >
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
                          {g.title}
                        </span>
                        {g.scope ? <span style={sx({ marginLeft: "auto", ...mono, color: "var(--ink-dim)" })}>{g.scope}</span> : null}
                      </div>
                      <For each={g.items}>
                        {(it) => <Row it={it} />}
                      </For>
                    </div>
                  );
                }}
              </For>
            </div>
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

  function Row(rp: { it: HotkeyItem }): JSX.Element {
    const it = rp.it;
    const [hov, setHov] = createSignal(false);
    // Memos, so a keystroke restyles only the rows whose visibility or highlight changes.
    const visible = createMemo(() => shown().has(it));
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
        data-hotkey-row
        title={title()}
        onClick={() => props.onEdit?.(it.id || it.label)}
        onMouseEnter={() => setHov(true)}
        onMouseLeave={() => setHov(false)}
        style={sx({
          display: visible() ? "flex" : "none",
          alignItems: "center",
          gap: "6px",
          minHeight: "var(--h-menu-row)",
          padding: "1px 2px",
          borderRadius: "var(--radius)",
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
            flex: 1,
            minWidth: 0,
            fontSize: "var(--text-row)",
            color: it.changed ? "var(--ink-emph)" : "var(--ink-menu)",
            textShadow: "var(--carve)",
            textWrap: "pretty",
          })}
        >
          <Hit text={it.label} q={Q()} />
        </span>
        <Show when={others()}>
          <span style={sx({ flex: "none", ...mono, fontWeight: 600, color: "var(--warn-meta)" })}>!</span>
        </Show>
        <span style={sx({ flex: "none", minWidth: "44px", textAlign: "right" })}>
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
