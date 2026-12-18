// Port of components/dialogs/FileDialog.jsx (Forge DS snapshot 1797569150-6948).
//
// In-app file dialog: open a file, save as, or choose a folder — themed, and identical on every OS.
// Places: one list — Recent files, the app's fixed places, then the user's ★ favourites (pinned from the toolbar, × to unpin). | listing (detail or grid) | preview. Folders always sort first.
// Type filter: accepted types present in the folder become latching chips; 1 type = caption, >3 = top 3 + "+N" (expands inline, no dropdown).
// Keys: ↑↓ select · Enter open/confirm · ⌫ or ⌘↑ parent · ⌥←/⌥→ history · ⌘L or / type a path · type-ahead jumps · Esc backs out (path edit → new folder → cancel).
// fs(path) returns entries[] | null (loading) | { error }. The dialog owns navigation state; the caller owns the filesystem.
//
// `fs` is called in a tracking scope: back it with a signal or store and the listing follows it
// (a folder that finishes loading, a folder made by onCreateFolder). Upstream calls it on every render.
//
// Deviation: the listing is virtualised (docs/design/forge-web.md, "Performance"; a folder can
// hold thousands of files). List rows are a fixed 22px, so only the rows in view of the listing's
// ScrollArea mount. The grid mounts every tile up to GRID_ALL entries, as upstream lays it out;
// past that it reserves two label lines per tile so its rows are one height, and mounts by grid
// row. The listing is filtered and sorted once per change of folder, filter or sort (one shared
// collator), not per render, and the arrow keys bring the selection into view in either view
// (upstream scrolls only the list, and steps the grid by a 92px column estimate; here the grid's
// real column count). Two upstream bugs are fixed: keys typed into the new-folder name reached
// the listing's handler, so Backspace went up a folder and letters jumped the selection (the
// listing now handles only its own keys), and Escape and presses are stopped with native
// listeners so the controls inside keep their delegated handlers (README, "Stopping a press").

import {
  batch,
  createMemo,
  createSelector,
  createSignal,
  For,
  type JSX,
  mergeProps,
  onCleanup,
  onMount,
  Show,
  untrack,
} from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow, uniformOffsets } from "../foundation/virtual.ts";
import { Checkbox } from "../forms/Checkbox.tsx";
import { SearchField } from "../forms/SearchField.tsx";
import { FIELD_H, wellStyle } from "../forms/wellStyle.ts";
import { Button } from "../keys/Button.tsx";
import { FilterChip } from "../keys/FilterChip.tsx";
import { Icon, renderGlyph } from "../keys/Icon.tsx";
import { IconKey } from "../keys/IconKey.tsx";
import { Key } from "../keys/Key.tsx";
import { ScrollArea } from "../layout/ScrollArea.tsx";
import {
  baseOf,
  capStyle,
  EntryIcon,
  extOf,
  type FileEntry,
  FolderGlyph,
  fmtDate,
  fmtSize,
  isHidden,
  samePath,
} from "./fileKit.tsx";

/** What `fs` returns for a folder: its entries, null while loading, or an error. */
export type FileListing = FileEntry[] | null | { error: string };
/** One of the app's fixed places. */
export interface FilePlace {
  label: string;
  path: string[];
  glyph?: string;
}
/** A user pin. */
export interface FileFavourite {
  path: string[];
  label?: string;
}
/** What `onConfirm` receives. */
export interface FileConfirm {
  path: string[];
  name?: string;
  entry?: FileEntry;
  replaces?: boolean;
}

/** In-app file dialog — open a file, save as, or choose a folder. Places | detail-or-grid listing | preview, typed path, filter, type toggles, hidden toggle, new folder. */
export interface FileDialogProps {
  mode?: "open" | "save" | "folder";
  title?: string;
  /** Listing for a path (segments under the root). Return null while loading, { error } on failure. */
  fs: (path: string[]) => FileListing;
  /** Read once. */
  initialPath?: string[];
  /** First breadcrumb, e.g. "~" or the project name. */
  rootLabel?: string;
  /** The app's fixed places, top of the Places list. Can't be unpinned. */
  places?: FilePlace[];
  /** User pins, listed under the fixed places with a ★ (dupes of a fixed place are skipped). ☆ in the toolbar pins, × on hover unpins. Read once. */
  favourites?: FileFavourite[];
  onFavouritesChange?: (favs: FileFavourite[]) => void;
  /** Adds a Recent place listing these (each with `dir`). */
  recent?: FileEntry[];
  /** Accepted extensions, e.g. ["lvl", "prefab"]. Those present become type toggles (2–3 chips; 1 = caption; >3 = top 3 + "+N"). */
  accept?: string[];
  /** Read once. */
  defaultName?: string;
  /** Appended on save when missing; shown as a suffix in the name well. */
  saveExt?: string;
  /** Read once. */
  initialView?: "list" | "grid";
  onConfirm?: (r: FileConfirm) => void;
  onCancel?: () => void;
  onCreateFolder?: (path: string[], name: string) => void;
  width?: number;
  height?: number;
  /** Position over the nearest positioned ancestor instead of the viewport. */
  inline?: boolean;
  /** Clock for "Today / Yesterday" dates. */
  now?: number;
  /** Focus the listing (or the name well when saving) on mount. Default true. Read once. */
  autoFocus?: boolean;
}

const ROW = 22;
const COLS = "minmax(0,1fr) 112px 62px 58px";
const TILE_MIN = 86;
const TILE_GAP = 4;
/** Grid entries mounted all at once, as upstream lays them out; past this the grid is virtualised. */
export const GRID_ALL = 300;

type SortBy = "name" | "modified" | "size" | "kind";
interface Loc {
  path: string[];
  inRecent: boolean;
}
/** The new-folder row, ahead of the entries while one is being named. */
const NEW_DIR = { name: "\u0000new", kind: "folder" } as const satisfies FileEntry;
type Cell = FileEntry;

const byName = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
const byExt = new Intl.Collator();
const gridStyle: SxStyle = {
  display: "grid",
  gridTemplateColumns: `repeat(auto-fill, minmax(${TILE_MIN}px, 1fr))`,
  gap: `${TILE_GAP}px`,
};
const mono: SxStyle = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
const ellipsis: SxStyle = { whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" };

/** Columns `repeat(auto-fill, minmax(86px, 1fr))` with a 4px gap makes in `width` px (at least one). */
export function fileGridColumns(width: number): number {
  return Math.max(1, Math.floor((width + TILE_GAP) / (TILE_MIN + TILE_GAP)));
}

/** Focus `el` once it is in the document (Solid runs refs before insertion). */
const focusSoon = (el: HTMLInputElement) => queueMicrotask(() => el.focus());

export function FileDialog(rawProps: FileDialogProps): JSX.Element {
  const props = mergeProps(
    {
      mode: "open" as const,
      fs: (() => []) as (path: string[]) => FileListing,
      initialPath: [] as string[],
      rootLabel: "~",
      places: [] as FilePlace[],
      favourites: [] as FileFavourite[],
      defaultName: "",
      initialView: "list" as const,
      width: 820,
      height: 520,
      inline: false,
      autoFocus: true,
    },
    rawProps,
  );
  const init = untrack(() => ({
    path: props.initialPath,
    view: props.initialView,
    name: props.defaultName,
    favs: props.favourites,
    autoFocus: props.autoFocus,
  }));
  const [path, setPath] = createSignal<string[]>(init.path);
  const [inRecent, setInRecent] = createSignal(false);
  const [hist, setHist] = createSignal<{ back: Loc[]; fwd: Loc[] }>({ back: [], fwd: [] });
  const [sel, setSel] = createSignal<string | null>(null);
  const [view, setView] = createSignal<"list" | "grid">(init.view);
  const [sort, setSort] = createSignal<{ by: SortBy; dir: number }>({ by: "name", dir: 1 });
  const [q, setQ] = createSignal("");
  const [off, setOff] = createSignal<string[]>([]);
  const [more, setMore] = createSignal(false);
  const [hidden, setHidden] = createSignal(false);
  const [name, setName] = createSignal(init.name);
  const [nameFocus, setNameFocus] = createSignal(false);
  const [editPath, setEditPath] = createSignal<string | null>(null);
  const [pathErr, setPathErr] = createSignal<string | null>(null);
  const [newDir, setNewDir] = createSignal<string | null>(null);
  const [favs, setFavs] = createSignal<FileFavourite[]>(init.favs);
  const [listFocus, setListFocus] = createSignal(false);
  const [hov, setHov] = createSignal<string | null>(null);
  const isHov = createSelector(hov);
  let list: HTMLDivElement | undefined;
  let nameRef: HTMLInputElement | undefined;
  let rowsEl: HTMLDivElement | undefined;
  const ta = { s: "", t: 0 };
  const folderMode = () => props.mode === "folder";
  onMount(() => {
    if (!init.autoFocus) return;
    (props.mode === "save" ? nameRef : list)?.focus();
    if (props.mode === "save" && nameRef) nameRef.setSelectionRange(0, baseOf(name()).length);
  });

  const reset = () => {
    setSel(null);
    setQ("");
    setOff([]);
    setMore(false);
    setNewDir(null);
    setEditPath(null);
    setPathErr(null);
  };
  const here = (): Loc => ({ path: path(), inRecent: inRecent() });
  const go = (p: string[], recentView = false) =>
    batch(() => {
      const h = here();
      setHist((x) => ({ back: [...x.back, h], fwd: [] }));
      setPath(p);
      setInRecent(recentView);
      reset();
    });
  const back = () => {
    const x = hist();
    if (!x.back.length) return;
    const b = x.back[x.back.length - 1];
    batch(() => {
      setHist({ back: x.back.slice(0, -1), fwd: [here(), ...x.fwd] });
      setPath(b.path);
      setInRecent(b.inRecent);
      reset();
    });
  };
  const fwd = () => {
    const x = hist();
    if (!x.fwd.length) return;
    const f = x.fwd[0];
    batch(() => {
      setHist({ back: [...x.back, here()], fwd: x.fwd.slice(1) });
      setPath(f.path);
      setInRecent(f.inRecent);
      reset();
    });
  };
  const up = () => {
    if (inRecent()) return;
    if (path().length) go(path().slice(0, -1));
  };

  const raw = createMemo<FileListing>(() => (inRecent() ? props.recent || [] : props.fs(path())));
  const loading = () => raw() == null;
  const error = () => {
    const r = raw();
    return r && !Array.isArray(r) ? r.error || "Can't read this folder" : null;
  };
  const all = createMemo<FileEntry[]>(() => {
    const r = raw();
    return Array.isArray(r) ? r : [];
  });
  const hiddenCount = createMemo(() => {
    let n = 0;
    for (const e of all()) if (isHidden(e)) n++;
    return n;
  });
  const shownHidden = createMemo(() => (hidden() ? all() : all().filter((e) => !isHidden(e))));
  const acc = createMemo(() =>
    props.accept?.length ? props.accept.map((a) => a.replace(/^\./, "").toLowerCase()) : null,
  );
  // One pass: per-type counts of the files a type chip would cover, and the accepted-out count.
  const typeInfo = createMemo(() => {
    const a = acc();
    const typeCount: Record<string, number> = {};
    let otherFiles = 0;
    for (const e of shownHidden()) {
      if (e.kind === "folder") continue;
      const x = extOf(e.name);
      if (!a || a.includes(x)) typeCount[x] = (typeCount[x] || 0) + 1;
      else otherFiles++;
    }
    const types = Object.keys(typeCount).sort((p, q2) => typeCount[q2] - typeCount[p] || p.localeCompare(q2));
    return { typeCount, types, otherFiles };
  });
  const types = () => typeInfo().types;
  const ql = () => q().trim().toLowerCase();
  const visible = createMemo<FileEntry[]>(() => {
    const a = acc();
    const o = off();
    const fm = folderMode();
    const qq = ql();
    const fileOK = (e: FileEntry) =>
      e.kind === "folder" || fm || ((!a || a.includes(extOf(e.name))) && !o.includes(extOf(e.name)));
    const out = shownHidden().filter((e) => fileOK(e) && (!qq || e.name.toLowerCase().includes(qq)));
    if (inRecent()) return out.sort((x, y) => (y.modified || 0) - (x.modified || 0));
    const { by, dir } = sort();
    return out.sort((x, y) => {
      if ((x.kind === "folder") !== (y.kind === "folder")) return x.kind === "folder" ? -1 : 1;
      const v =
        by === "size"
          ? (x.size || 0) - (y.size || 0)
          : by === "modified"
            ? (x.modified || 0) - (y.modified || 0)
            : by === "kind"
              ? byExt.compare(extOf(x.name), extOf(y.name))
              : 0;
      return (v || byName.compare(x.name, y.name)) * (v ? dir : by === "name" ? dir : 1);
    });
  });
  // First index of each name (Recent can list one name twice; upstream's find takes the first).
  const index = createMemo(() => {
    const m = new Map<string, number>();
    visible().forEach((e, i) => {
      if (!m.has(e.name)) m.set(e.name, i);
    });
    return m;
  });
  const pickable = (e: FileEntry) => !(folderMode() && e.kind !== "folder");
  const selIndex = () => {
    const s = sel();
    return s == null ? -1 : (index().get(s) ?? -1);
  };
  const selE = (): FileEntry | null => {
    const i = selIndex();
    return i >= 0 ? visible()[i] : null;
  };
  const curName = () => (inRecent() ? "Recent" : path().length ? path()[path().length - 1] : props.rootLabel);

  const choose = (e: FileEntry) =>
    batch(() => {
      setSel(e.name);
      if (props.mode === "save" && e.kind !== "folder") setName(e.name);
    });
  const enter = (e: FileEntry | null) => {
    if (!e) return;
    if (e.kind === "folder") {
      go(inRecent() && e.dir ? [...e.dir, e.name] : [...path(), e.name]);
      return;
    }
    if (props.mode === "open") props.onConfirm?.({ path: inRecent() && e.dir ? e.dir : path(), name: e.name, entry: e });
  };
  const ext = () => (props.saveExt ? props.saveExt.replace(/^\./, "") : "");
  const saveName = () => {
    const n = name().trim();
    return !n ? "" : props.saveExt && extOf(n) !== ext() ? `${n}.${ext()}` : n;
  };
  const nameErr = () => (props.mode === "save" && /[/\\:]/.test(name()) ? "Names can't contain / \\ or :" : null);
  const willReplace = () =>
    props.mode === "save" && !nameErr() && all().some((e) => e.kind !== "folder" && e.name === saveName());
  const primary = () => {
    const s = selE();
    if (props.mode === "open") return enter(s);
    if (props.mode === "folder") {
      props.onConfirm?.({ path: s && s.kind === "folder" && !inRecent() ? [...path(), s.name] : path() });
      return;
    }
    if (s && s.kind === "folder" && document.activeElement === list) return enter(s);
    if (saveName() && !nameErr()) props.onConfirm?.({ path: path(), name: saveName(), replaces: willReplace() });
  };
  const primaryLabel = () =>
    props.mode === "save"
      ? willReplace()
        ? "Replace"
        : "Save"
      : props.mode === "folder"
        ? "Choose"
        : selE()?.kind === "folder"
          ? "Open folder"
          : "Open";
  const primaryOff = () =>
    props.mode === "open"
      ? !selE()
      : props.mode === "save"
        ? !saveName() || !!nameErr() || inRecent()
        : !!(inRecent() && !selE()) || !!error();
  const folderTarget = () => {
    const s = selE();
    return s && s.kind === "folder" && !inRecent() ? [...path(), s.name] : path();
  };

  const startPath = () =>
    batch(() => {
      setEditPath(inRecent() ? `${props.rootLabel}/` : [props.rootLabel, ...path()].join("/"));
      setPathErr(null);
    });
  const commitPath = () => {
    const segs = (editPath() ?? "").trim().split("/").filter(Boolean);
    const p = segs[0] === props.rootLabel ? segs.slice(1) : segs;
    const r = untrack(() => props.fs(p));
    if (!Array.isArray(r) && r != null) {
      setPathErr(r.error || "No such folder");
      return;
    }
    batch(() => {
      setEditPath(null);
      go(p);
    });
  };
  const pinned = () => !inRecent() && favs().some((f) => samePath(f.path, path()));
  const fixedHere = () => !inRecent() && props.places.some((p) => samePath(p.path, path()));
  const setFavsOut = (n: FileFavourite[]) => {
    setFavs(n);
    props.onFavouritesChange?.(n);
  };
  const unpin = (p: string[]) => setFavsOut(favs().filter((f) => !samePath(f.path, p)));
  const togglePin = () =>
    setFavsOut(pinned() ? favs().filter((f) => !samePath(f.path, path())) : [...favs(), { path: path() }]);
  const newDirErr = () => {
    const n = newDir();
    if (n == null) return null;
    const t = n.trim().toLowerCase();
    return all().some((e) => e.name.toLowerCase() === t)
      ? "Already exists"
      : /[/\\:]/.test(n)
        ? "Can't contain / \\ or :"
        : null;
  };
  const commitDir = () => {
    const n = (newDir() ?? "").trim();
    if (!n || newDirErr()) return;
    props.onCreateFolder?.(path(), n);
    batch(() => {
      setNewDir(null);
      setSel(n);
    });
    list?.focus();
  };

  // ── The listing's window ──
  const making = createMemo(() => newDir() != null);
  const lead = () => (making() ? 1 : 0);
  const cells = createMemo<Cell[]>(() => (making() ? [NEW_DIR, ...visible()] : visible()));
  const [gridW, setGridW] = createSignal(0);
  onMount(() => {
    if (!rowsEl || typeof ResizeObserver === "undefined") return;
    setGridW(rowsEl.clientWidth);
    const ro = new ResizeObserver(() => rowsEl && setGridW(rowsEl.clientWidth));
    ro.observe(rowsEl);
    onCleanup(() => ro.disconnect());
  });
  // Without layout (jsdom) assume four columns.
  const cols = () => (view() === "grid" ? (gridW() > 0 ? fileGridColumns(gridW()) : 4) : 1);
  const virtGrid = () => view() === "grid" && cells().length > GRID_ALL;
  // A reserved-label tile: 6 + 52 + 5 + 26 + 5.
  const tileH = createRowHeight(() => rowsEl, 94);
  const gridRows = () => Math.ceil(cells().length / cols());
  const offsets = createMemo(() =>
    view() === "list"
      ? uniformOffsets(cells().length, ROW)
      : virtGrid()
        ? uniformOffsets(gridRows(), tileH() + TILE_GAP)
        : uniformOffsets(0, 0),
  );
  const win = createVirtualWindow({ el: () => rowsEl, offsets });
  const range = (): [number, number] =>
    view() === "list"
      ? [win.start(), win.end()]
      : virtGrid()
        ? [win.start() * cols(), Math.min(cells().length, win.end() * cols())]
        : [0, cells().length];
  const slice = createMemo(() => {
    const [a, b] = range();
    return cells().slice(a, b);
  });
  const before = () => (view() === "list" || virtGrid() ? offsets()[win.start()] : 0);
  const after = () =>
    view() === "list"
      ? offsets()[cells().length] - offsets()[win.end()]
      : virtGrid()
        ? Math.max(0, (gridRows() - win.end()) * (tileH() + TILE_GAP))
        : 0;
  /** Bring visible entry `j` into view. */
  const reveal = (j: number) => {
    const c = j + lead();
    if (view() === "list") win.scrollToIndex(c);
    else if (virtGrid()) win.scrollToIndex(Math.floor(c / cols()));
    else rowsEl?.querySelector(`[data-fd-cell="${c}"]`)?.scrollIntoView({ block: "nearest" });
  };

  const listKey = (e: KeyboardEvent) => {
    // Keys typed into the new-folder name bubble here; they are the input's, not the listing's.
    if (e.target !== e.currentTarget) return;
    const vis = visible();
    const i = selIndex();
    const mv = (j: number) => {
      if (j < 0 || j >= vis.length) return;
      choose(vis[j]);
      reveal(j);
    };
    const c = cols();
    if (e.key === "ArrowDown") {
      e.preventDefault();
      mv(i < 0 ? 0 : i + c);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (e.metaKey || e.ctrlKey) up();
      else mv(i < 0 ? 0 : i - c);
    } else if (view() === "grid" && e.key === "ArrowRight" && !e.altKey) {
      e.preventDefault();
      mv(i + 1);
    } else if (view() === "grid" && e.key === "ArrowLeft" && !e.altKey) {
      e.preventDefault();
      mv(i - 1);
    } else if (e.key === "Enter") {
      e.preventDefault();
      const s = selE();
      if (s && s.kind === "folder") enter(s);
      else primary();
    } else if (e.key === "Backspace") {
      e.preventDefault();
      up();
    } else if (e.key === "/" || ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "l")) {
      e.preventDefault();
      startPath();
    } else if (e.key.length === 1 && !e.metaKey && !e.ctrlKey && !e.altKey) {
      const t = Date.now();
      ta.s = (t - ta.t < 700 ? ta.s : "") + e.key.toLowerCase();
      ta.t = t;
      const j = vis.findIndex((x) => x.name.toLowerCase().startsWith(ta.s));
      if (j >= 0) mv(j);
    }
  };
  const surfaceKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      stopAtSurface(e);
      if (editPath() != null) {
        setEditPath(null);
        list?.focus();
      } else if (newDir() != null) {
        setNewDir(null);
        list?.focus();
      } else props.onCancel?.();
      return;
    }
    if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      back();
    }
    if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      fwd();
    }
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "l") {
      e.preventDefault();
      startPath();
    }
  };

  interface PlaceRow {
    label: string;
    path?: string[];
    glyph?: string;
    recent?: boolean;
    fav?: boolean;
    divider?: boolean;
  }
  const placeRows = createMemo<PlaceRow[]>(() => {
    const fixed: PlaceRow[] = [
      ...(props.recent ? [{ label: "Recent files", glyph: "◷", recent: true }] : []),
      ...props.places,
    ];
    const favRows: PlaceRow[] = favs()
      .filter((f) => !props.places.some((p) => samePath(p.path, f.path)))
      .map((f) => ({
        label: f.label || (f.path.length ? f.path[f.path.length - 1] : props.rootLabel),
        path: f.path,
        fav: true,
      }));
    return [...fixed, ...(favRows.length ? [{ label: "", divider: true }] : []), ...favRows];
  });
  const hasFavRows = () => placeRows().some((p) => p.fav);
  const sortBy = (by: SortBy) => setSort((s) => ({ by, dir: s.by === by ? -s.dir : 1 }));
  const head = (id: SortBy, label: string, align?: "right") => (
    <span
      onClick={() => !inRecent() && sortBy(id)}
      style={sx({
        padding: "5px 9px",
        fontFamily: "var(--font-mono)",
        fontSize: "9px",
        letterSpacing: "0.12em",
        textTransform: "uppercase",
        textAlign: align || "left",
        color: sort().by === id && !inRecent() ? "var(--ink-menu)" : "var(--ink-body-2)",
        cursor: inRecent() ? "default" : "pointer",
        textShadow: "0 -1px 0 rgba(0,0,0,0.6)",
        whiteSpace: "nowrap",
      })}
    >
      {label}
      {sort().by === id && !inRecent() ? (sort().dir > 0 ? " ▾" : " ▴") : ""}
    </span>
  );
  const typeChips = () => (types().length > 3 && !more() ? types().slice(0, 3) : types());
  const rowBg = (on: boolean, h: boolean, z: number) =>
    on ? (listFocus() ? "var(--accent)" : "rgba(255,255,255,0.1)") : h ? "var(--row-hover)" : z % 2 ? "var(--row-zebra)" : "transparent";

  const state = () =>
    loading()
      ? "loading"
      : error()
        ? "error"
        : !all().length && newDir() == null
          ? "empty"
          : !visible().length && newDir() == null
            ? "none"
            : null;
  const stateHint = () => {
    const s = state();
    if (s === "error") return error();
    if (s === "empty") return folderMode() || inRecent() ? "" : `Nothing in ${curName()}`;
    if (ql()) return `for “${q().trim()}” in ${curName()}`;
    const other = typeInfo().otherFiles;
    if (off().length && types().length) return "All file types are toggled off";
    if (other) return `${other} other file${other > 1 ? "s" : ""} · not .${(acc() ?? []).join(" / .")}`;
    if (hiddenCount()) return `${hiddenCount()} hidden`;
    return "";
  };
  const stateBox = () => (
    <Show when={state()}>
      {(s) => (
        <div
          style={sx({
            position: "absolute",
            inset: 0,
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            justifyContent: "center",
            gap: "6px",
            textAlign: "center",
            padding: "0 24px",
            pointerEvents: s() === "loading" ? "none" : "auto",
          })}
        >
          <Show when={s() !== "loading"}>
            <span style={sx({ ...capStyle, color: s() === "error" ? "var(--danger-hint)" : "var(--ink-caption)" })}>
              {s() === "error"
                ? `Can't open ${curName()}`
                : s() === "empty"
                  ? inRecent()
                    ? "No recent files"
                    : "Empty folder"
                  : ql()
                    ? "No matches"
                    : "Nothing to show"}
            </span>
            <span style={sx({ ...mono, color: "var(--ink-dim)", textWrap: "pretty" })}>{stateHint()}</span>
            <Show
              when={s() === "none" && off().length && types().length}
              fallback={
                <Show when={s() === "none" && !ql() && hiddenCount() && !hidden()}>
                  <Button variant="ghost" onClick={() => setHidden(true)}>
                    Show hidden
                  </Button>
                </Show>
              }
            >
              <Button variant="ghost" onClick={() => setOff([])}>
                Show all types
              </Button>
            </Show>
          </Show>
        </div>
      )}
    </Show>
  );
  const dirInput = (style: SxStyle) => (
    <input
      ref={focusSoon}
      value={newDir() ?? ""}
      spellcheck={false}
      onInput={(e) => setNewDir(e.currentTarget.value)}
      onFocus={(e) => e.currentTarget.select()}
      on:keydown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          commitDir();
        }
        if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          setNewDir(null);
          list?.focus();
        }
      }}
      onBlur={() => {
        const n = newDir();
        if (!newDirErr() && n && n.trim()) commitDir();
        else setNewDir(null);
      }}
      style={sx(
        wellStyle({ focused: true, invalid: !!newDirErr() }),
        { height: "18px", padding: "0 5px", fontSize: "var(--text-menu)" },
        style,
      )}
    />
  );

  const newDirRow = () => (
    <Show
      when={view() === "list"}
      fallback={
        <div
          style={sx({
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            gap: "5px",
            padding: "6px 4px",
            borderRadius: "var(--radius)",
            background: "var(--row-hover)",
          })}
        >
          <span style={sx({ height: "52px", display: "flex", alignItems: "center" })}>
            <FolderGlyph size={40} />
          </span>
          {dirInput({ textAlign: "center" })}
        </div>
      }
    >
      <div
        style={sx({
          display: "grid",
          gridTemplateColumns: COLS,
          alignItems: "center",
          height: `${ROW}px`,
          background: "var(--row-hover)",
        })}
      >
        <span style={sx({ display: "flex", alignItems: "center", gap: "7px", padding: "0 9px" })}>
          <FolderGlyph size={14} />
          {dirInput({ flex: 1 })}
        </span>
        <span
          style={sx({
            ...mono,
            gridColumn: "2 / -1",
            padding: "0 9px",
            textAlign: "right",
            color: newDirErr() ? "var(--danger-hint)" : "var(--ink-dim)",
          })}
        >
          {newDirErr() || "↵ create · esc cancel"}
        </span>
      </div>
    </Show>
  );

  const entryCell = (e: FileEntry, c: () => number) => {
    const i = () => c() - lead();
    const on = () => e.name === sel() && pickable(e);
    const h = () => isHov(`r${i()}`);
    const dis = () => !pickable(e);
    const ink = () => on() && listFocus();
    const hid = isHidden(e);
    const click = () => {
      if (!dis()) choose(e);
      list?.focus();
    };
    const dbl = () => {
      if (dis()) return;
      if (e.kind === "folder" || props.mode === "open") enter(e);
      else if (props.mode === "save") primary();
    };
    const enterRow = () => setHov(`r${i()}`);
    const leaveRow = () => setHov(null);
    return (
      <Show
        when={view() === "list"}
        fallback={
          <div
            data-vrow=""
            data-fd-cell={c()}
            on:mousedown={click}
            onDblClick={dbl}
            onMouseEnter={enterRow}
            onMouseLeave={leaveRow}
            title={e.name}
            style={sx({
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              gap: "5px",
              padding: "6px 4px 5px",
              borderRadius: "var(--radius)",
              cursor: "default",
              userSelect: "none",
              opacity: dis() ? 0.4 : hid ? 0.55 : 1,
              background: on() ? (listFocus() ? "var(--accent)" : "rgba(255,255,255,0.1)") : h() && !dis() ? "var(--row-hover)" : "transparent",
              boxShadow: on() && listFocus() ? "var(--row-select-inset)" : "none",
            })}
          >
            <span style={sx({ height: "52px", display: "flex", alignItems: "center", justifyContent: "center" })}>
              <EntryIcon e={e} size={e.thumb ? 52 : 40} on={ink()} />
            </span>
            <span
              style={sx({
                width: "100%",
                height: virtGrid() ? "26px" : undefined,
                fontSize: "10.5px",
                lineHeight: "13px",
                textAlign: "center",
                overflow: "hidden",
                display: "-webkit-box",
                WebkitLineClamp: 2,
                WebkitBoxOrient: "vertical",
                wordBreak: "break-word",
                color: ink() ? "var(--ink-on-accent)" : "var(--ink-row)",
                fontWeight: on() ? 500 : 400,
              })}
            >
              {e.name}
            </span>
          </div>
        }
      >
        <div
          data-fd-cell={c()}
          on:mousedown={click}
          onDblClick={dbl}
          onMouseEnter={enterRow}
          onMouseLeave={leaveRow}
          title={inRecent() && e.dir ? [props.rootLabel, ...e.dir, e.name].join("/") : undefined}
          style={sx({
            display: "grid",
            gridTemplateColumns: COLS,
            alignItems: "center",
            height: `${ROW}px`,
            cursor: "default",
            userSelect: "none",
            opacity: dis() ? 0.4 : hid ? 0.55 : 1,
            paddingRight: "var(--scroll-gutter, 0px)",
            background: rowBg(on(), h() && !dis(), i()),
            boxShadow: on()
              ? listFocus()
                ? "var(--row-select-inset)"
                : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)"
              : "none",
          })}
        >
          <span style={sx({ display: "flex", alignItems: "center", gap: "7px", padding: "0 9px", minWidth: 0 })}>
            <EntryIcon e={e} size={14} on={ink()} />
            <span
              style={sx({
                flex: 1,
                minWidth: 0,
                fontSize: "var(--text-menu)",
                ...ellipsis,
                color: ink() ? "var(--ink-on-accent)" : on() ? "var(--ink-max)" : "var(--ink-title)",
                fontWeight: on() ? 500 : 400,
                textShadow: ink() ? "none" : "var(--carve)",
              })}
            >
              {e.name}
            </span>
          </span>
          <span style={sx({ ...mono, padding: "0 9px", textAlign: "right", color: dim(ink()), whiteSpace: "nowrap" })}>
            {fmtDate(e.modified, props.now)}
          </span>
          <span style={sx({ ...mono, padding: "0 9px", textAlign: "right", color: dim(ink()) })}>
            {e.kind === "folder" ? (e.count != null ? e.count : "—") : fmtSize(e.size)}
          </span>
          <span style={sx({ ...mono, padding: "0 9px", textAlign: "right", color: dim(ink()), ...ellipsis })}>
            {inRecent()
              ? e.dir?.length
                ? e.dir[e.dir.length - 1]
                : props.rootLabel
              : e.kind === "folder"
                ? "folder"
                : extOf(e.name) || "file"}
          </span>
        </div>
      </Show>
    );
  };
  const dim = (ink: boolean) => (ink ? "var(--ink-on-accent-2)" : "var(--ink-caption)");

  const crumbs = () =>
    inRecent()
      ? [{ l: "Recent", p: null as string[] | null }]
      : [{ l: props.rootLabel, p: [] as string[] | null }, ...path().map((s, i) => ({ l: s, p: path().slice(0, i + 1) }))];

  const surface = (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={props.title}
      onKeyDown={surfaceKey}
      onMouseDown={stopAtSurface}
      style={sx({
        width: `${props.width}px`,
        height: `${props.height}px`,
        maxWidth: "100%",
        maxHeight: "100%",
        display: "flex",
        flexDirection: "column",
        borderRadius: "var(--radius-panel)",
        background: "var(--surface-dialog)",
        backdropFilter: "blur(18px)",
        border: "1px solid var(--edge-sheet)",
        boxShadow: "var(--shadow-sheet)",
        overflow: "hidden",
        color: "var(--ink-row)",
        fontFamily: "var(--font-sans)",
        fontSize: "11px",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "6px",
          padding: "9px 10px 9px 14px",
          borderBottom: "1px solid var(--rule)",
        })}
      >
        <span
          style={sx({
            fontSize: "12.5px",
            fontWeight: 600,
            color: "var(--ink-value)",
            marginRight: "8px",
            whiteSpace: "nowrap",
          })}
        >
          {props.title || (props.mode === "save" ? "Save as" : props.mode === "folder" ? "Choose folder" : "Open")}
        </span>
        <IconKey glyph="‹" title="Back (⌥←)" disabled={!hist().back.length} onClick={back} />
        <IconKey glyph="›" title="Forward (⌥→)" disabled={!hist().fwd.length} onClick={fwd} />
        <IconKey glyph="↑" title="Enclosing folder (⌘↑)" disabled={inRecent() || !path().length} onClick={up} />
        <div style={sx({ flex: 1, minWidth: 0 })}>
          <Show
            when={editPath() != null}
            fallback={
              <div
                onClick={(e) => {
                  if (e.target === e.currentTarget) startPath();
                }}
                title="Click empty space or press ⌘L to type a path"
                style={sx(wellStyle({}), {
                  display: "flex",
                  alignItems: "center",
                  gap: "1px",
                  padding: "0 4px",
                  overflow: "hidden",
                  cursor: "text",
                })}
              >
                <For each={crumbs()}>
                  {(c, i) => {
                    const last = () => i() === crumbs().length - 1;
                    return (
                      <>
                        <span
                          onClick={() => !last() && c.p && go(c.p)}
                          onMouseEnter={() => setHov(`c${i()}`)}
                          onMouseLeave={() => setHov(null)}
                          style={sx({
                            padding: "2px 5px",
                            borderRadius: "var(--radius)",
                            whiteSpace: "nowrap",
                            cursor: last() ? "text" : "pointer",
                            fontFamily: i() === 0 && !inRecent() ? "var(--font-mono)" : "var(--font-sans)",
                            fontSize: "11px",
                            flexShrink: last() ? 0 : 1,
                            minWidth: last() ? "auto" : "14px",
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            background: isHov(`c${i()}`) && !last() ? "rgba(255,255,255,0.09)" : "transparent",
                            color: last() ? "var(--ink-value)" : "var(--ink-glyph)",
                            fontWeight: last() ? 500 : 400,
                          })}
                        >
                          {c.l}
                        </span>
                        <Show when={!last()}>
                          <span style={sx({ fontSize: "10px", color: "var(--ink-disabled-glyph)", flex: "none" })}>›</span>
                        </Show>
                      </>
                    );
                  }}
                </For>
              </div>
            }
          >
            <div style={sx({ position: "relative" })}>
              <input
                ref={focusSoon}
                value={editPath() ?? ""}
                spellcheck={false}
                onInput={(e) =>
                  batch(() => {
                    setEditPath(e.currentTarget.value);
                    setPathErr(null);
                  })
                }
                onFocus={(e) => e.currentTarget.select()}
                on:keydown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    commitPath();
                  }
                }}
                onBlur={() => !pathErr() && setEditPath(null)}
                style={sx(wellStyle({ focused: true, invalid: !!pathErr() }), {
                  fontFamily: "var(--font-mono)",
                  fontSize: "var(--text-dense)",
                })}
              />
              <Show when={pathErr()}>
                <span
                  style={sx({
                    position: "absolute",
                    right: "8px",
                    top: 0,
                    height: FIELD_H,
                    display: "flex",
                    alignItems: "center",
                    ...mono,
                    color: "var(--danger-hint)",
                    pointerEvents: "none",
                  })}
                >
                  {pathErr()}
                </span>
              </Show>
            </div>
          </Show>
        </div>
        <IconKey
          glyph={pinned() ? "star:fill" : "star"}
          held={pinned()}
          title={fixedHere() ? "Already in Places" : pinned() ? "Unpin from Places" : "Pin to Places"}
          disabled={inRecent() || fixedHere()}
          onClick={togglePin}
        />
        <div style={sx({ width: "190px", flex: "none" })}>
          <SearchField value={q()} onChange={setQ} placeholder={`Filter ${curName()}`} />
        </div>
        <div
          style={sx({
            display: "flex",
            gap: "2px",
            padding: "2px",
            borderRadius: "var(--radius)",
            background: "rgba(0,0,0,0.4)",
            border: "1px solid var(--well-border)",
            boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)",
          })}
        >
          <IconKey glyph="≡" size={20} hollow held={view() === "list"} title="List" onClick={() => setView("list")} />
          <IconKey glyph="▦" size={20} hollow held={view() === "grid"} title="Grid" onClick={() => setView("grid")} />
        </div>
        <IconKey
          glyph="+"
          title="New folder (⇧⌘N)"
          disabled={inRecent() || loading() || !!error()}
          onClick={() =>
            batch(() => {
              setNewDir("New folder");
              setSel(null);
            })
          }
        />
      </div>
      <div style={sx({ flex: 1, minHeight: 0, display: "grid", gridTemplateColumns: "164px minmax(0,1fr) 204px" })}>
        <div
          style={sx({
            borderRight: "1px solid var(--rule)",
            background: "rgba(0,0,0,0.16)",
            overflow: "auto",
            padding: "8px 0",
            display: "flex",
            flexDirection: "column",
          })}
        >
          <span style={sx({ ...capStyle, padding: "0 12px 4px" })}>Places</span>
          <div style={sx({ display: "flex", flexDirection: "column" })}>
            <For each={placeRows()}>
              {(p, pi) => (
                <Show
                  when={!p.divider}
                  fallback={
                    <span
                      style={sx({
                        height: "1px",
                        margin: "5px 12px",
                        background: "rgba(0,0,0,0.4)",
                        boxShadow: "0 1px 0 rgba(255,255,255,0.05)",
                      })}
                    />
                  }
                >
                  {(() => {
                    const on = () => (p.recent ? inRecent() : !inRecent() && samePath(p.path, path()));
                    const h = () => isHov(`p${pi()}`);
                    return (
                      <div
                        onClick={() => (p.recent ? !inRecent() && go(path(), true) : p.path && go(p.path))}
                        onMouseEnter={() => setHov(`p${pi()}`)}
                        onMouseLeave={() => setHov(null)}
                        title={p.fav && p.path ? [props.rootLabel, ...p.path].join("/") : undefined}
                        style={sx({
                          display: "flex",
                          alignItems: "center",
                          gap: "7px",
                          height: `${ROW}px`,
                          margin: "0 5px",
                          padding: "0 3px 0 7px",
                          borderRadius: "var(--radius)",
                          cursor: "default",
                          userSelect: "none",
                          background: on() ? "rgba(255,255,255,0.1)" : h() ? "var(--row-hover)" : "transparent",
                          boxShadow: on() ? "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)" : "none",
                        })}
                      >
                        <Show
                          when={p.fav}
                          fallback={
                            <Show when={p.glyph} fallback={<FolderGlyph size={12} />}>
                              <span
                                style={sx({
                                  width: "15px",
                                  textAlign: "center",
                                  fontSize: "11px",
                                  color: on() ? "var(--accent-glyph)" : "var(--ink-muted)",
                                })}
                              >
                                {renderGlyph(p.glyph)}
                              </span>
                            </Show>
                          }
                        >
                          <span
                            style={sx({
                              width: "15px",
                              textAlign: "center",
                              fontSize: "10px",
                              color: on() ? "var(--warn-meta)" : "oklch(0.78 0.1 85)",
                              display: "flex",
                              justifyContent: "center",
                            })}
                          >
                            <Icon name="star" weight="fill" size="var(--icon-row)" />
                          </span>
                        </Show>
                        <span
                          style={sx({
                            flex: 1,
                            minWidth: 0,
                            fontSize: "var(--text-menu)",
                            ...ellipsis,
                            color: on() ? "var(--ink-max)" : "var(--ink-title)",
                            fontWeight: on() ? 500 : 400,
                          })}
                        >
                          {p.label}
                        </span>
                        <Show when={p.fav && h()}>
                          <span
                            onClick={(e) => {
                              e.stopPropagation();
                              if (p.path) unpin(p.path);
                            }}
                            style={sx({ display: "flex", borderRadius: "var(--radius)", overflow: "hidden" })}
                          >
                            <Key tone="ghost" size={16} pad="0" travel={1} title="Unpin">
                              ×
                            </Key>
                          </span>
                        </Show>
                      </div>
                    );
                  })()}
                </Show>
              )}
            </For>
            <Show when={!hasFavRows()}>
              <span style={sx({ ...mono, padding: "6px 12px 0", color: "var(--ink-disabled)", textWrap: "pretty" })}>
                The star key in the toolbar pins a folder here
              </span>
            </Show>
          </div>
        </div>
        <div style={sx({ display: "flex", flexDirection: "column", minWidth: 0, minHeight: 0 })}>
          <div
            style={sx({
              display: "flex",
              alignItems: "center",
              gap: "4px",
              minHeight: "30px",
              padding: "0 6px 0 10px",
              borderBottom: "1px solid rgba(0,0,0,0.35)",
              flexWrap: "wrap",
            })}
          >
            <Show
              when={!folderMode()}
              fallback={<span style={sx({ ...mono, color: "var(--ink-dim)" })}>Folders only · files shown for context</span>}
            >
              <Show
                when={types().length > 1}
                fallback={
                  <Show
                    when={types().length === 1}
                    fallback={
                      <span style={sx({ ...mono, color: "var(--ink-dim)" })}>
                        {loading() || error() ? "" : acc() ? `No .${(acc() ?? []).join(" / .")} files here` : "No files here"}
                      </span>
                    }
                  >
                    <span style={sx({ ...mono, color: "var(--ink-dim)" })}>
                      Showing <span style={{ color: "var(--ink-value)" }}>.{types()[0]}</span> ·{" "}
                      {typeInfo().typeCount[types()[0]]}
                    </span>
                  </Show>
                }
              >
                <For each={typeChips()}>
                  {(t) => (
                    <FilterChip
                      on={!off().includes(t)}
                      onChange={(v) => setOff((o) => (v ? o.filter((x) => x !== t) : [...o, t]))}
                    >
                      .{t}
                      <span style={sx({ ...mono, fontSize: "9px", marginLeft: "5px", opacity: 0.7 })}>
                        {typeInfo().typeCount[t]}
                      </span>
                    </FilterChip>
                  )}
                </For>
                <Show when={types().length > 3}>
                  <FilterChip on={false} onChange={() => setMore(!more())}>
                    {more() ? "fewer" : `+${types().length - 3}`}
                  </FilterChip>
                </Show>
              </Show>
            </Show>
            <span style={{ flex: "1" }} />
            <Checkbox
              checked={hidden()}
              onChange={setHidden}
              label={`Hidden${hiddenCount() ? ` · ${hiddenCount()}` : ""}`}
            />
          </div>
          <div
            ref={list}
            tabIndex={0}
            on:keydown={listKey}
            onFocus={() => setListFocus(true)}
            onBlur={() => setListFocus(false)}
            style={sx({
              position: "relative",
              flex: 1,
              minHeight: 0,
              display: "flex",
              flexDirection: "column",
              outline: "none",
              background: "rgba(0,0,0,0.12)",
            })}
          >
            <Show when={view() === "list"}>
              <div
                style={sx({
                  display: "grid",
                  gridTemplateColumns: COLS,
                  background: "linear-gradient(180deg, rgba(255,255,255,0.07), rgba(255,255,255,0.02))",
                  borderBottom: "1px solid var(--rule)",
                  boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)",
                })}
              >
                {head("name", "Name")}
                {head("modified", "Modified", "right")}
                {head("size", "Size", "right")}
                {inRecent() ? head("kind", "Folder", "right") : head("kind", "Kind", "right")}
              </div>
            </Show>
            <ScrollArea
              overlay
              height={0}
              style={{ height: "100%", flex: 1, border: "none", borderRadius: 0, background: "transparent", boxShadow: "none" }}
            >
              <div
                data-fd-scroll=""
                style={sx(
                  view() === "grid" ? { padding: "8px calc(8px + var(--scroll-gutter, 0px)) 8px 8px" } : {},
                )}
              >
                <Show when={loading()}>
                  <div style={sx(view() === "grid" ? gridStyle : {})}>
                  <For each={[0, 1, 2, 3, 4, 5, 6]}>
                    {(i) => (
                      <div style={sx({ height: `${ROW}px`, display: "flex", alignItems: "center", gap: "8px", padding: "0 9px" })}>
                        <span
                          style={sx({ width: "14px", height: "12px", borderRadius: "2px", background: "rgba(255,255,255,0.07)" })}
                        />
                        <span
                          style={sx({
                            width: `${70 + ((i * 37) % 90)}px`,
                            height: "7px",
                            borderRadius: "2px",
                            background: "rgba(255,255,255,0.07)",
                          })}
                        />
                      </div>
                    )}
                  </For>
                  </div>
                </Show>
                <div ref={rowsEl} data-fd-rows="">
                  <div style={{ height: `${before()}px` }} />
                  <div style={sx(view() === "grid" ? gridStyle : {})}>
                    <For each={slice()}>
                      {(cell, local) => {
                        const c = () => range()[0] + local();
                        return cell === NEW_DIR ? newDirRow() : entryCell(cell, c);
                      }}
                    </For>
                  </div>
                  <div style={{ height: `${after()}px` }} />
                </div>
              </div>
            </ScrollArea>
            {stateBox()}
          </div>
        </div>
        <Preview
          e={selE()}
          curName={curName()}
          count={all().length}
          hiddenCount={hiddenCount()}
          shown={visible().length}
          now={props.now}
          inRecent={inRecent()}
          rootLabel={props.rootLabel}
        />
      </div>
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "8px",
          padding: "9px 12px",
          background: "var(--surface-status-opaque)",
          borderTop: "1px solid var(--rule)",
        })}
      >
        <Show
          when={props.mode === "save"}
          fallback={
            <span style={sx({ ...mono, color: "var(--ink-dim)", ...ellipsis, minWidth: 0 })}>
              <Show
                when={props.mode !== "folder"}
                fallback={
                  <>
                    Choose <span style={{ color: "var(--ink-value)" }}>{[props.rootLabel, ...folderTarget()].join("/")}</span>
                  </>
                }
              >
                <Show
                  when={selE() && selE()?.kind !== "folder"}
                  fallback={
                    `${visible().length} item${visible().length === 1 ? "" : "s"}` +
                    (hiddenCount() && !hidden() ? ` · ${hiddenCount()} hidden` : "")
                  }
                >
                  <span style={{ color: "var(--ink-value)" }}>{selE()?.name}</span>
                </Show>
              </Show>
            </span>
          }
        >
          <span style={sx({ ...capStyle, color: "var(--ink-label)" })}>Name</span>
          <div style={sx({ position: "relative", width: "300px" })}>
            <input
              ref={nameRef}
              value={name()}
              spellcheck={false}
              onInput={(e) => setName(e.currentTarget.value)}
              onFocus={() => setNameFocus(true)}
              onBlur={() => setNameFocus(false)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  primary();
                }
              }}
              style={sx(wellStyle({ focused: nameFocus(), invalid: !!nameErr() }), {
                paddingRight: props.saveExt ? "44px" : "7px",
              })}
            />
            <Show when={props.saveExt && extOf(name()) !== ext()}>
              <span
                style={sx({
                  position: "absolute",
                  right: "8px",
                  top: 0,
                  height: FIELD_H,
                  display: "flex",
                  alignItems: "center",
                  ...mono,
                  color: "var(--ink-dim)",
                  pointerEvents: "none",
                })}
              >
                .{ext()}
              </span>
            </Show>
          </div>
          <span
            style={sx({
              ...mono,
              color: nameErr() ? "var(--danger-hint)" : willReplace() ? "var(--warn-meta)" : "var(--ink-dim)",
              ...ellipsis,
              minWidth: 0,
            })}
          >
            {nameErr() ||
              (willReplace() ? "Replaces the existing file" : inRecent() ? "Pick a folder to save into" : `in ${curName()}`)}
          </span>
        </Show>
        <span style={{ flex: "1" }} />
        <Button onClick={props.onCancel && (() => props.onCancel?.())}>Cancel</Button>
        <Button variant={willReplace() ? "danger" : "primary"} disabled={primaryOff()} onClick={primary}>
          {primaryLabel()}
        </Button>
      </div>
    </div>
  );
  return (
    <div
      style={sx({
        position: props.inline ? "absolute" : "fixed",
        inset: 0,
        zIndex: "var(--z-sheet)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        background: "rgba(4,6,8,0.45)",
        backdropFilter: "blur(3px)",
        padding: "12px",
      })}
    >
      {surface}
    </div>
  );
}

function Preview(props: {
  e: FileEntry | null;
  curName: string;
  count: number;
  hiddenCount: number;
  shown: number;
  now?: number;
  inRecent: boolean;
  rootLabel: string;
}): JSX.Element {
  const row = (k: string, v: JSX.Element) => (
    <div style={sx({ display: "grid", gridTemplateColumns: "62px minmax(0,1fr)", gap: "6px", alignItems: "baseline" })}>
      <span style={sx({ ...capStyle, color: "var(--ink-label)" })}>{k}</span>
      <span
        style={sx({
          fontFamily: "var(--font-mono)",
          fontSize: "var(--text-meta)",
          color: "var(--ink-value)",
          wordBreak: "break-word",
        })}
      >
        {v}
      </span>
    </div>
  );
  const rows = (): JSX.Element[] => {
    const e = props.e;
    if (!e)
      return [
        row("Items", props.shown + (props.count !== props.shown ? ` of ${props.count}` : "")),
        props.hiddenCount ? row("Hidden", props.hiddenCount) : null,
      ];
    return [
      row("Kind", e.kind === "folder" ? "Folder" : `${(extOf(e.name) || "file").toUpperCase()} file`),
      e.kind === "folder" ? (e.count != null ? row("Items", e.count) : null) : row("Size", fmtSize(e.size)),
      row("Modified", fmtDate(e.modified, props.now)),
      props.inRecent && e.dir ? row("Where", [props.rootLabel, ...e.dir].join("/")) : null,
      ...(e.info || []).map(([k, v]) => row(k, v)),
    ];
  };
  return (
    <div
      style={sx({
        borderLeft: "1px solid var(--rule)",
        background: "rgba(0,0,0,0.16)",
        padding: "12px",
        display: "flex",
        flexDirection: "column",
        gap: "10px",
        minWidth: 0,
        overflow: "auto",
      })}
    >
      <div
        style={sx({
          height: "132px",
          flex: "none",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          borderRadius: "var(--radius)",
          background: "var(--well-deep)",
          border: "1px solid var(--edge-hard)",
          boxShadow: "var(--well-inset-tall)",
        })}
      >
        <Show when={props.e} fallback={<FolderGlyph size={48} />} keyed>
          {(e) => <EntryIcon e={e} size={e.thumb ? 112 : 56} />}
        </Show>
      </div>
      <span
        style={sx({
          fontSize: "12px",
          fontWeight: 500,
          color: "var(--ink-max)",
          wordBreak: "break-word",
          lineHeight: 1.35,
        })}
      >
        {props.e ? props.e.name : props.curName}
      </span>
      <div style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>{rows()}</div>
      <Show when={!props.e}>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-meta)",
            color: "var(--ink-disabled)",
            marginTop: "auto",
          })}
        >
          Select an item to preview
        </span>
      </Show>
    </div>
  );
}
