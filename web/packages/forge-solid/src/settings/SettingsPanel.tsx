// Port of components/settings/SettingsPanel.jsx (Forge DS snapshot 1797569150-6948).
//
// Typed settings window body: tabs across the top (DockPanel header), pages as vertical tabs
// on the left, sections of SettingRows on the right. Search spans every tab.
// A page may instead carry `content` — its own body (a SettingList, a status readout) — and report
// `changed`, `onRestore`, `badge` and `search` itself, so lists that are not typed rows live in the same window.
//
// Deviations:
// - A custom page's `content` function runs once each time the page is shown, not on every
//   render: the context it gets has live getters (`values`, `query`, `onChange`), so it reads them
//   reactively instead of being re-run.
// - Search results are keyed by "tab/page" and rows by their setting, so typing a value into a
//   result row (or narrowing the query) keeps the rows that stay.
// - A page's sections and the search results are windowed (foundation/virtual.ts): headers, rows
//   and custom result bodies are one flat list of measured rows, and only those near the view are
//   mounted. A search matching every setting of a large schema otherwise mounts every row and its
//   control (about 430 ms at 2 000 settings). The row holding focus stays mounted while it is
//   scrolled away, so an edit in progress is never lost.

import {
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  Show,
  untrack,
} from "solid-js";
import { createMeasuredOffsets, createOrderedRows, createVirtualWindow } from "../foundation/virtual.ts";
import { DockPanel, type DockTab } from "../chrome/DockPanel.tsx";
import { FileDialog, type FileFavourite, type FileListing, type FilePlace } from "../dialogs/FileDialog.tsx";
import { sx } from "../foundation/sx.ts";
import { SearchField } from "../forms/SearchField.tsx";
import { renderGlyph } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { SettingSection } from "./SettingList.tsx";
import { browseOpts, type Setting, SettingRow, SettingsHost, type SettingsHostValue, segsPath } from "./SettingRow.tsx";

// biome-ignore lint/suspicious/noExplicitAny: values are keyed by Setting.key and typed by Setting.type.
type Values = Record<string, any>;

export interface SettingsSection {
  title: string;
  settings: Setting[];
  /** Small keys right-aligned in the 28px header — sits 5px clear above and below. */
  action?: JSX.Element;
}

/** What SettingsPanel hands a custom page's `content` and `search`. */
export interface SettingsPageContext {
  /** Jump to a tab and page; clears the search. */
  go: (tabId: string, pageId?: string) => void;
  /** The live search, trimmed and lower-cased ("" when not searching). */
  readonly query: string;
  readonly values: Values;
  // biome-ignore lint/suspicious/noExplicitAny: as Values.
  readonly onChange?: (key: string, value: any) => void;
}

export interface SettingsPage {
  id: string;
  label: string;
  glyph?: string;
  /** Typed rows. Omit when the page has `content`. */
  sections?: SettingsSection[];
  /** A custom body under the page title — SettingSection + SettingList, a status readout. Replaces `sections`. */
  content?: JSX.Element | ((ctx: SettingsPageContext) => JSX.Element);
  /** Custom page: how many of its values differ from default (nav count, tab dot, footer total). */
  changed?: number;
  /** Custom page: shows Restore Defaults (enabled while `changed` > 0). */
  onRestore?: () => void;
  /** Custom page: overrides when Restore Defaults is disabled (default: `changed` is 0). */
  restoreOff?: boolean;
  /** Tooltip on Restore Defaults. */
  restoreTitle?: string;
  /** Replaces the nav count with a word, e.g. "1 down". */
  badge?: JSX.Element;
  badgeTone?: "changed" | "danger" | "warn" | "muted";
  /** Custom page: its search hits — `count` adds to the total, `content` renders under a "Tab › Page" header. */
  search?: (query: string, ctx: SettingsPageContext) => { count: number; content: JSX.Element } | null;
  /** Custom page: extra words that match the page itself (shown as an "Open <Page> ›" key). */
  keywords?: string[];
  /** Footer text while this page is open. Plain paths get "saved to". */
  file?: string;
}

export interface SettingsTab {
  id: string;
  label: string;
  pages: SettingsPage[];
}

/** Schema-driven settings window: top tabs · vertical page tabs · typed SettingRows or custom pages · cross-tab search. */
export interface SettingsPanelProps {
  schema?: SettingsTab[];
  /** Current values keyed by Setting.key. Missing keys read as the setting's default. */
  values?: Values;
  // biome-ignore lint/suspicious/noExplicitAny: as Values.
  onChange?: (key: string, value: any) => void;
  tab?: string;
  onTab?: (id: string) => void;
  /** Controlled page per tab: { [tabId]: pageId }. */
  page?: Record<string, string>;
  onPage?: (tabId: string, pageId: string) => void;
  /** Controlled search text (raw, as typed). */
  query?: string;
  onQuery?: (q: string) => void;
  onClose?: () => void;
  /** Where settings persist — shown in the footer: "~/.forge/editor.toml" */
  file?: string;
  /** Fill the parent with no border or shadow. width/height are ignored. */
  frameless?: boolean;
  width?: number;
  height?: number;
  navWidth?: number;
  /** Filesystem for path settings' … key — the FileDialog opens over the panel. Omit and the key is disabled. */
  fs?: (path: string[]) => FileListing;
  /** First breadcrumb; "~" writes values as "~/a/b", anything else as "/a/b". */
  rootLabel?: string;
  places?: FilePlace[];
  favourites?: FileFavourite[];
  onFavouritesChange?: (favs: FileFavourite[]) => void;
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const val = (s: Setting, values: Values) => (values[s.key] === undefined ? s.default : values[s.key]);
const isChanged = (s: Setting, values: Values) => !same(val(s, values), s.default);
const allSettings = (p: SettingsPage) => (p.sections || []).flatMap((x) => x.settings);
const hits = (s: Setting, q: string) =>
  `${s.label} ${s.description || ""} ${(s.keywords || []).join(" ")} ${s.key}`.toLowerCase().includes(q);
// A custom page reports its own changed count; a schema page counts its rows.
const pageChanged = (p: SettingsPage, values: Values) =>
  p.changed != null ? p.changed : allSettings(p).filter((s) => isChanged(s, values)).length;
const BADGE_INK: Record<string, string> = {
  changed: "var(--accent-dirty)",
  match: "var(--accent-match)",
  danger: "var(--danger-hint)",
  warn: "var(--warn-soft-ink)",
  muted: "var(--ink-muted)",
};
const hasBadge = (p: SettingsPage) => p.badge != null && p.badge !== "";

interface NavPage {
  id: string;
  label: string;
  glyph?: string;
  page?: SettingsPage;
}

function Nav(props: {
  pages: NavPage[];
  value?: string | null;
  onChange: (id: string) => void;
  values: Values;
  counts?: Record<string, number>;
}): JSX.Element {
  const [ring, fp] = useFocusRing();
  const [hov, setHov] = createSignal<string | null>(null);
  const refs = new Map<string, HTMLElement>();
  const key = (e: KeyboardEvent, i: number) => {
    const d = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = props.pages[Math.max(0, Math.min(props.pages.length - 1, i + d))];
    props.onChange(n.id);
    refs.get(n.id)?.focus();
  };
  return (
    <div role="tablist" aria-orientation="vertical" style={sx({ display: "flex", flexDirection: "column", gap: "1px" })}>
      <For each={props.pages}>
        {(p, i) => {
          const a = () => p.id === props.value;
          const h = () => hov() === p.id;
          // Search hits show their count; otherwise a page's own badge (e.g. "1 down") wins over its changed count.
          const n = (): JSX.Element => {
            if (props.counts) return props.counts[p.id];
            if (p.page && hasBadge(p.page)) return p.page.badge;
            return p.page ? pageChanged(p.page, props.values) : 0;
          };
          const ink = () =>
            props.counts
              ? BADGE_INK.match
              : p.page && hasBadge(p.page)
                ? BADGE_INK[p.page.badgeTone || "muted"] || BADGE_INK.muted
                : BADGE_INK.changed;
          return (
            <span
              ref={(el) => refs.set(p.id, el)}
              role="tab"
              aria-selected={a()}
              tabIndex={a() ? 0 : -1}
              onKeyDown={(e) => key(e, i())}
              onFocus={fp.onFocus}
              onBlur={fp.onBlur}
              onClick={() => props.onChange(p.id)}
              onMouseEnter={() => setHov(p.id)}
              onMouseLeave={() => setHov(null)}
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "7px",
                height: "22px",
                padding: "0 7px",
                boxSizing: "border-box",
                borderRadius: "var(--radius)",
                cursor: "pointer",
                userSelect: "none",
                fontSize: "11px",
                background: a()
                  ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.05))"
                  : h()
                    ? "var(--row-hover)"
                    : "transparent",
                border: `1px solid ${a() ? "rgba(0,0,0,0.5)" : "transparent"}`,
                boxShadow: a() ? "var(--tab-active-inset)" : "none",
                color: a() ? "var(--ink-max)" : "var(--ink-tab)",
                textShadow: "var(--carve)",
                ...ringStyle(ring() && a(), "inset"),
              })}
            >
              {p.glyph ? (
                <span
                  style={sx({
                    width: "11px",
                    flex: "none",
                    textAlign: "center",
                    fontSize: "10px",
                    color: a() ? "var(--ink-icon)" : "var(--ink-caption)",
                  })}
                >
                  {renderGlyph(p.glyph)}
                </span>
              ) : null}
              <span style={sx({ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" })}>
                {p.label}
              </span>
              <Show when={n()}>
                <span style={sx({ flex: "none", fontFamily: "var(--font-mono)", fontSize: "9px", color: ink() })}>{n()}</span>
              </Show>
            </span>
          );
        }}
      </For>
    </div>
  );
}

function PageHead(props: {
  label: string;
  restoreOff?: boolean;
  onRestore?: () => void;
  restoreTitle?: string;
}): JSX.Element {
  return (
    <div style={sx({ display: "flex", alignItems: "center", gap: "8px", height: "30px", paddingTop: "4px" })}>
      <span style={sx({ fontSize: "11.5px", fontWeight: 600, color: "var(--ink-title)", textShadow: "var(--carve)" })}>
        {props.label}
      </span>
      {props.onRestore ? (
        <span style={sx({ marginLeft: "auto" })}>
          <Key
            tone="ghost"
            pad="2px 8px"
            fontSize={10.5}
            disabled={props.restoreOff}
            title={props.restoreTitle}
            onClick={() => props.onRestore?.()}
          >
            Restore Defaults
          </Key>
        </span>
      ) : null}
    </div>
  );
}

interface SearchResult {
  key: string;
  tab: SettingsTab;
  page: SettingsPage;
  count: number;
  settings?: Setting[];
  content?: JSX.Element;
}

/** One row of the windowed body: a section header, a setting, or a custom page's search hits. */
type Item =
  | { key: string; kind: "head"; title: string; action?: JSX.Element }
  | { key: string; kind: "row"; setting: Setting }
  | { key: string; kind: "custom"; title: string; content: JSX.Element };

// Heights until a row is measured: the 28px header plus its 10px gap; a row's 16px padding around
// a 22px control, and two lines more with a description; a custom result's body.
const estimate = (it: Item | undefined): number =>
  !it ? 40 : it.kind === "head" ? 38 : it.kind === "row" ? (it.setting.description ? 70 : 40) : 120;

/** The windowed list of headers and rows (see the header). */
function SettingItems(props: {
  items: Item[];
  values: Values;
  set: (k: string, v: unknown) => void;
  highlight?: string;
}): JSX.Element {
  let box: HTMLDivElement | undefined;
  const keys = createMemo(() => props.items.map((it) => it.key), [], { equals: sameList });
  const at = createMemo(() => new Map(props.items.map((it, i) => [it.key, i])));
  const geo = createMeasuredOffsets({ keys, estimate: (i) => estimate(props.items[i]) });
  const win = createVirtualWindow({ el: () => box, offsets: geo.offsets });
  // The row holding focus, kept mounted when it leaves the window.
  const [held, setHeld] = createSignal<string | null>(null);
  const heldOut = createMemo(() => {
    const k = held();
    const i = k == null ? undefined : at().get(k);
    return i != null && (i < win.start() || i >= win.end()) ? (k as string) : null;
  });
  // The window plus the held row, in row order, mounted by createOrderedRows: the held row keeps its
  // element, never moved, so it keeps its focus as it leaves and re-enters the window.
  const mounted = createMemo(
    () => {
      const range = keys().slice(win.start(), win.end());
      const k = heldOut();
      if (k == null) return range;
      return (at().get(k) ?? 0) < win.start() ? [k, ...range] : [...range, k];
    },
    [],
    { equals: sameList },
  );
  const total = () => geo.offsets()[keys().length] ?? 0;
  const top = () => geo.offsets()[win.start()] ?? 0;
  const renderItem = (k: string) => {
    // The last item seen under this key, so a row being removed never reads a missing one.
    const it = createMemo<Item | undefined>((prev) => {
      const i = at().get(k);
      return i == null ? prev : props.items[i];
    });
    const kind = untrack(() => it()?.kind);
    if (kind === "head") {
      const h = () => it() as Extract<Item, { kind: "head" }>;
      return <SettingSection title={h().title} action={h().action} />;
    }
    if (kind === "row") {
      const s = () => (it() as Extract<Item, { kind: "row" }>).setting;
      return <SettingRow setting={s()} value={props.values[s().key]} onChange={props.set} highlight={props.highlight} />;
    }
    const c = () => it() as Extract<Item, { kind: "custom" }>;
    return <SettingSection title={c().title}>{c().content}</SettingSection>;
  };
  // In the window a row is in flow under the top padding; the held row outside it sits at its offset.
  const wrap = (k: string): Element => {
    const out = () => heldOut() === k;
    return (
      <div
        ref={(el) => geo.observe(el, k)}
        data-setting-item={k}
        style={{
          display: "flow-root",
          position: out() ? "absolute" : undefined,
          left: out() ? "0" : undefined,
          right: out() ? "0" : undefined,
          top: out() ? `${geo.offsets()[at().get(k) ?? 0]}px` : undefined,
        }}
      >
        {renderItem(k)}
      </div>
    ) as Element;
  };
  const [rows, setRows] = createSignal<HTMLDivElement>();
  createOrderedRows({ parent: rows, keys: mounted, render: wrap });
  return (
    <div
      ref={(el) => {
        box = el;
        setRows(el);
      }}
      onFocusIn={(e) => {
        const row = (e.target as Element).closest("[data-setting-item]");
        setHeld(row?.getAttribute("data-setting-item") ?? null);
      }}
      onFocusOut={(e) => {
        if (!box?.contains(e.relatedTarget as Node | null)) setHeld(null);
      }}
      style={{
        position: "relative",
        "box-sizing": "border-box",
        height: `${total()}px`,
        "padding-top": `${top()}px`,
      }}
    >
      {/* Rows are mounted by createOrderedRows, in row order, so Tab walks them top to bottom. */}
    </div>
  );
}

const sameKeys = (a: string[] | null, b: string[] | null) =>
  a === b || (!!a && !!b && a.length === b.length && a.every((x, i) => x === b[i]));
const sameList = <T,>(a: T[], b: T[]) => a.length === b.length && a.every((x, i) => x === b[i]);

export function SettingsPanel(rawProps: SettingsPanelProps): JSX.Element {
  const props = mergeProps(
    {
      schema: [] as SettingsTab[],
      values: {} as Values,
      frameless: false,
      width: 640,
      height: 460,
      navWidth: 158,
      rootLabel: "~",
    },
    rawProps,
  );
  const [browsing, setBrowsing] = createSignal<{
    s: Setting;
    value: string;
    onPick: (path: string) => void;
  } | null>(null);
  const host: SettingsHostValue = {
    get canBrowse() {
      return !!props.fs;
    },
    browse: (s, value, onPick) => setBrowsing({ s, value, onPick }),
  };
  const [tabS, setTabS] = createSignal(untrack(() => props.schema[0]?.id));
  const tab = () => props.tab ?? tabS();
  const setTab = (id: string) => {
    setTabS(id);
    props.onTab?.(id);
  };
  const cur = createMemo(() => props.schema.find((t) => t.id === tab()) || props.schema[0]);
  const [pageBy, setPageBy] = createSignal<Record<string, string>>({});
  const page = createMemo(() => {
    const c = cur();
    if (!c) return undefined;
    const t = tab() ?? "";
    const id = props.page?.[t] || pageBy()[t] || c.pages[0]?.id;
    return c.pages.find((p) => p.id === id) || c.pages[0];
  });
  const setPage = (t: string, p: string) => {
    setPageBy((x) => ({ ...x, [t]: p }));
    props.onPage?.(t, p);
  };
  const [qS, setQS] = createSignal("");
  const q = () => props.query ?? qS();
  const setQ = (v: string) => {
    setQS(v);
    props.onQuery?.(v);
  };
  const Q = createMemo(() => q().trim().toLowerCase());
  // Handed to custom pages: jump anywhere (clears the search), and the live query.
  const go = (t: string, p?: string) => {
    setQ("");
    setTab(t);
    if (p) setPage(t, p);
  };
  const ctx: SettingsPageContext = {
    go,
    get query() {
      return Q();
    },
    get values() {
      return props.values;
    },
    get onChange() {
      return props.onChange;
    },
  };
  const set = (k: string, v: unknown) => props.onChange?.(k, v);

  const results = createMemo((): SearchResult[] | null => {
    const query = Q();
    if (!query) return null;
    const out: SearchResult[] = [];
    for (const t of props.schema) {
      for (const p of t.pages) {
        const key = `${t.id}/${p.id}`;
        if (p.content != null) {
          const r = p.search ? p.search(query, ctx) : null;
          if (r?.count) {
            out.push({ key, tab: t, page: p, count: r.count, content: r.content });
            continue;
          }
          if (`${p.label} ${(p.keywords || []).join(" ")}`.toLowerCase().includes(query))
            out.push({
              key,
              tab: t,
              page: p,
              count: 1,
              content: (
                <div style={sx({ display: "flex", justifyContent: "flex-end", paddingTop: "6px" })}>
                  <Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => go(t.id, p.id)}>
                    {`Open ${p.label} ›`}
                  </Key>
                </div>
              ),
            });
          continue;
        }
        const ss = allSettings(p).filter((s) => hits(s, query));
        if (ss.length) out.push({ key, tab: t, page: p, count: ss.length, settings: ss });
      }
    }
    return out;
  });
  // Keyed views of the results, so a narrower query keeps the sections and rows that stay.
  const resultKeys = createMemo(() => results()?.map((r) => r.key) ?? null, null, { equals: sameKeys });
  const byKey = createMemo(() => new Map((results() ?? []).map((r) => [r.key, r])));
  const searchNav = createMemo((): NavPage[] =>
    (resultKeys() ?? []).map((k) => {
      const r = untrack(byKey).get(k) as SearchResult;
      return { id: k, label: r.page.label, glyph: r.page.glyph };
    }),
  );
  const counts = createMemo(() => Object.fromEntries((results() ?? []).map((r) => [r.key, r.count])));
  // The search results as one flat list of rows: a "Tab › Page" header and its settings, or a
  // custom page's hits under its header.
  const searchItems = createMemo((): Item[] => {
    const out: Item[] = [];
    for (const r of results() ?? []) {
      const title = `${r.tab.label}  ›  ${r.page.label}`;
      if (r.settings) {
        out.push({ key: `h:${r.key}`, kind: "head", title });
        for (const s of r.settings) out.push({ key: `r:${r.key}/${s.key}`, kind: "row", setting: s });
      } else out.push({ key: `c:${r.key}`, kind: "custom", title, content: r.content });
    }
    return out;
  });
  const total = () => (results() ?? []).reduce((a, r) => a + r.count, 0);

  const curNav = createMemo((): NavPage[] =>
    (cur()?.pages ?? []).map((p) => ({ id: p.id, label: p.label, glyph: p.glyph, page: p })),
  );

  // A schema page's sections as one flat list of rows.
  const pageItems = createMemo((): Item[] => {
    const p = page();
    if (!p || p.content != null) return [];
    const out: Item[] = [];
    (p.sections ?? []).forEach((sec, i) => {
      out.push({ key: `h:${p.id}/${i}`, kind: "head", title: sec.title, action: sec.action });
      for (const s of sec.settings) out.push({ key: `r:${p.id}/${s.key}`, kind: "row", setting: s });
    });
    return out;
  });

  const changedAll = () => props.schema.flatMap((t) => t.pages).reduce((a, p) => a + pageChanged(p, props.values), 0);
  const custom = () => page()?.content != null;
  const rowsChanged = createMemo(
    () => {
      const p = page();
      return p && p.content == null ? allSettings(p).filter((s) => isChanged(s, props.values)) : [];
    },
    [],
    { equals: sameList },
  );
  // One tab object per schema tab; the dot reads the changed count live.
  const tabs = createMemo((): DockTab[] =>
    props.schema.map((t) => ({
      id: t.id,
      label: (
        <span style={sx({ display: "flex", alignItems: "center", gap: "5px" })}>
          {t.label}
          <Show when={t.pages.reduce((a, p) => a + pageChanged(p, props.values), 0)}>
            <span style={sx({ width: "4px", height: "4px", borderRadius: "2px", background: "var(--accent-dirty)" })} />
          </Show>
        </span>
      ),
    })),
  );
  const footFile = () => {
    const p = page();
    return !Q() && p?.file ? p.file : props.file;
  };
  // A custom page's body, built once each time that page is shown (see the header).
  const customBody = createMemo(() => {
    const p = page();
    if (!p || p.content == null) return null;
    const c = p.content;
    return untrack(() => (typeof c === "function" ? c(ctx) : c));
  });

  return (
    <SettingsHost.Provider value={host}>
      <div
        style={sx({
          position: "relative",
          display: "flex",
          flexDirection: "column",
          fontFamily: "var(--font-sans)",
          overflow: "hidden",
          ...(props.frameless
            ? { flex: 1, width: "100%", height: "100%", minHeight: 0 }
            : {
                width: `${props.width}px`,
                maxWidth: "100%",
                height: `${props.height}px`,
                borderRadius: "var(--radius-panel)",
                border: "1px solid var(--rule)",
                boxShadow: "var(--shadow-inspector)",
              }),
        })}
      >
        <DockPanel
          tabs={tabs()}
          value={Q() ? undefined : tab()}
          onTab={(id) => {
            setQ("");
            setTab(id);
          }}
          onClose={props.onClose && (() => props.onClose?.())}
          style={{ flex: 1, background: "var(--surface-dock-opaque)" }}
        >
          <div style={sx({ display: "grid", gridTemplateColumns: `${props.navWidth}px minmax(0, 1fr)`, height: "100%" })}>
            <div
              style={sx({
                display: "flex",
                flexDirection: "column",
                gap: "8px",
                padding: "8px 6px",
                background: "rgba(0,0,0,0.18)",
                borderRight: "1px solid rgba(0,0,0,0.55)",
                boxShadow: "1px 0 0 rgba(255,255,255,0.03)",
                minHeight: 0,
                overflowY: "auto",
                scrollbarWidth: "none",
              })}
            >
              <SearchField value={q()} onChange={setQ} placeholder="Search settings" />
              <Show
                when={resultKeys()}
                fallback={
                  <Show when={cur()}>
                    <Nav
                      pages={curNav()}
                      value={page()?.id}
                      onChange={(id) => setPage(tab() ?? "", id)}
                      values={props.values}
                    />
                  </Show>
                }
              >
                <Show when={searchNav().length}>
                  <Nav
                    pages={searchNav()}
                    counts={counts()}
                    value={null}
                    onChange={(id) => {
                      const [t, p] = id.split("/");
                      go(t, p);
                    }}
                    values={props.values}
                  />
                </Show>
              </Show>
            </div>
            <div style={sx({ minHeight: 0, overflowY: "auto", scrollbarWidth: "thin", padding: "4px 14px 14px 22px" })}>
              <Show
                when={resultKeys()}
                fallback={
                  <Show when={page()}>
                    {(pg) => (
                      <Show
                        when={custom()}
                        fallback={
                          <>
                            <PageHead
                              label={pg().label}
                              restoreOff={!rowsChanged().length}
                              onRestore={() => {
                                for (const s of rowsChanged()) set(s.key, s.default);
                              }}
                            />
                            <SettingItems items={pageItems()} values={props.values} set={set} />
                          </>
                        }
                      >
                        <PageHead
                          label={pg().label}
                          onRestore={pg().onRestore}
                          restoreTitle={pg().restoreTitle}
                          restoreOff={pg().restoreOff != null ? pg().restoreOff : !pageChanged(pg(), props.values)}
                        />
                        {customBody()}
                      </Show>
                    )}
                  </Show>
                }
              >
                {(keys) => (
                  <Show
                    when={keys().length}
                    fallback={
                      <div
                        style={sx({
                          height: "100%",
                          display: "flex",
                          flexDirection: "column",
                          alignItems: "center",
                          justifyContent: "center",
                          gap: "6px",
                          color: "var(--ink-dim)",
                          fontSize: "11px",
                        })}
                      >
                        <span style={sx({ fontSize: "20px", color: "var(--ink-empty)" })}>⌕</span>
                        No settings match “{q().trim()}”
                      </div>
                    }
                  >
                    <div
                      style={sx({
                        paddingTop: "8px",
                        fontFamily: "var(--font-mono)",
                        fontSize: "var(--text-meta)",
                        color: "var(--ink-muted)",
                      })}
                    >
                      {total() === 1 ? "1 setting matches" : `${total()} settings match`} “{q().trim()}”
                    </div>
                    <SettingItems items={searchItems()} values={props.values} set={set} highlight={q().trim()} />
                  </Show>
                )}
              </Show>
            </div>
          </div>
        </DockPanel>
        <div
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "10px",
            height: "24px",
            padding: "0 10px",
            flexShrink: 0,
            background: "var(--surface-status-opaque)",
            borderTop: "1px solid var(--rule)",
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-meta)",
            color: "var(--ink-muted)",
          })}
        >
          <span>{changedAll() ? `${changedAll()} changed from default` : "all defaults"}</span>
          <Show when={footFile()}>
            {(f) => (
              <span
                style={sx({
                  marginLeft: "auto",
                  color: "var(--ink-dim)",
                  minWidth: 0,
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                })}
              >
                {/^(saved|kept) /.test(f()) ? f() : `saved to ${f()}`}
              </span>
            )}
          </Show>
        </div>
        <Show when={browsing() && props.fs ? browsing() : null}>
          {(b) => (
            <FileDialog
              inline
              {...untrack(() => browseOpts(b().s, b().value))}
              fs={props.fs as (path: string[]) => FileListing}
              rootLabel={props.rootLabel}
              places={props.places}
              favourites={props.favourites}
              onFavouritesChange={props.onFavouritesChange}
              width={Math.min(820, (props.frameless ? 820 : props.width) - 24)}
              height={Math.min(520, (props.frameless ? 520 : props.height) - 24)}
              onConfirm={(r) => {
                const cb = b();
                setBrowsing(null);
                cb.onPick(segsPath([...r.path, r.name ?? ""], props.rootLabel));
              }}
              onCancel={() => setBrowsing(null)}
            />
          )}
        </Show>
      </div>
    </SettingsHost.Provider>
  );
}
