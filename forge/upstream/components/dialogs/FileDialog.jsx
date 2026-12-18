import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { IconKey } from "../keys/IconKey.jsx";
import { FilterChip } from "../keys/FilterChip.jsx";
import { Button } from "../keys/Button.jsx";
import { Checkbox } from "../forms/Checkbox.jsx";
import { SearchField } from "../forms/SearchField.jsx";
import { ScrollArea } from "../layout/ScrollArea.jsx";
import { wellStyle, FIELD_H } from "../forms/wellStyle.js";
import { extOf, baseOf, isHidden, samePath, fmtSize, fmtDate, EntryIcon, FolderGlyph, capStyle } from "./fileKit.jsx";

// In-app file dialog: open a file, save as, or choose a folder — themed, and identical on every OS.
// Places: one list — Recent files, the app's fixed places, then the user's ★ favourites (pinned from the toolbar, × to unpin). | listing (detail or grid) | preview. Folders always sort first.
// Type filter: accepted types present in the folder become latching chips; 1 type = caption, >3 = top 3 + "+N" (expands inline, no dropdown).
// Keys: ↑↓ select · Enter open/confirm · ⌫ or ⌘↑ parent · ⌥←/⌥→ history · ⌘L or / type a path · type-ahead jumps · Esc backs out (path edit → new folder → cancel).
// fs(path) returns entries[] | null (loading) | { error }. The dialog owns navigation state; the caller owns the filesystem.
const ROW = 22;
const COLS = "minmax(0,1fr) 112px 62px 58px";

export function FileDialog({ mode = "open", title, fs = () => [], initialPath = [], rootLabel = "~", places = [], favourites = [], recent, accept, defaultName = "", saveExt,
  initialView = "list", onConfirm, onCancel, onCreateFolder, onFavouritesChange, width = 820, height = 520, inline = false, now, autoFocus = true }) {
  const [path, setPath] = React.useState(initialPath);
  const [inRecent, setInRecent] = React.useState(false);
  const [hist, setHist] = React.useState({ back: [], fwd: [] });
  const [sel, setSel] = React.useState(null);
  const [view, setView] = React.useState(initialView);
  const [sort, setSort] = React.useState({ by: "name", dir: 1 });
  const [q, setQ] = React.useState("");
  const [off, setOff] = React.useState([]);
  const [more, setMore] = React.useState(false);
  const [hidden, setHidden] = React.useState(false);
  const [name, setName] = React.useState(defaultName);
  const [nameFocus, setNameFocus] = React.useState(false);
  const [editPath, setEditPath] = React.useState(null);
  const [pathErr, setPathErr] = React.useState(null);
  const [newDir, setNewDir] = React.useState(null);
  const [favs, setFavs] = React.useState(favourites);
  const [listFocus, setListFocus] = React.useState(false);
  const [hov, setHov] = React.useState(null);
  const list = React.useRef(null), nameRef = React.useRef(null), ta = React.useRef({ s: "", t: 0 });
  const folderMode = mode === "folder";
  React.useEffect(() => { if (!autoFocus) return; (mode === "save" ? nameRef.current : list.current)?.focus(); if (mode === "save" && nameRef.current) nameRef.current.setSelectionRange(0, baseOf(name).length); }, []);

  const reset = () => { setSel(null); setQ(""); setOff([]); setMore(false); setNewDir(null); setEditPath(null); setPathErr(null); };
  const go = (p, recentView = false) => { setHist(h => ({ back: [...h.back, { path, inRecent }], fwd: [] })); setPath(p); setInRecent(recentView); reset(); };
  const back = () => { if (!hist.back.length) return; const b = hist.back[hist.back.length - 1]; setHist(h => ({ back: h.back.slice(0, -1), fwd: [{ path, inRecent }, ...h.fwd] })); setPath(b.path); setInRecent(b.inRecent); reset(); };
  const fwd = () => { if (!hist.fwd.length) return; const f = hist.fwd[0]; setHist(h => ({ back: [...h.back, { path, inRecent }], fwd: h.fwd.slice(1) })); setPath(f.path); setInRecent(f.inRecent); reset(); };
  const up = () => { if (inRecent) return; if (path.length) go(path.slice(0, -1)); };

  const raw = inRecent ? recent || [] : fs(path);
  const loading = raw == null, error = raw && !Array.isArray(raw) ? raw.error || "Can't read this folder" : null;
  const all = Array.isArray(raw) ? raw : [];
  const shownHidden = all.filter(e => hidden || !isHidden(e));
  const hiddenCount = all.filter(isHidden).length;
  const acc = accept && accept.length ? accept.map(a => a.replace(/^\./, "").toLowerCase()) : null;
  const typeCount = {};
  shownHidden.forEach(e => { if (e.kind !== "folder") { const x = extOf(e.name); if (!acc || acc.includes(x)) typeCount[x] = (typeCount[x] || 0) + 1; } });
  const types = Object.keys(typeCount).sort((a, b) => typeCount[b] - typeCount[a] || a.localeCompare(b));
  const otherFiles = shownHidden.filter(e => e.kind !== "folder" && acc && !acc.includes(extOf(e.name))).length;
  const ql = q.trim().toLowerCase();
  const fileOK = e => e.kind === "folder" || folderMode || ((!acc || acc.includes(extOf(e.name))) && !off.includes(extOf(e.name)));
  const cmp = (a, b) => {
    if ((a.kind === "folder") !== (b.kind === "folder")) return a.kind === "folder" ? -1 : 1;
    const by = sort.by, d = sort.dir;
    const v = by === "size" ? (a.size || 0) - (b.size || 0) : by === "modified" ? (a.modified || 0) - (b.modified || 0) : by === "kind" ? extOf(a.name).localeCompare(extOf(b.name)) : 0;
    return (v || a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" })) * (v ? d : by === "name" ? d : 1);
  };
  const visible = shownHidden.filter(e => fileOK(e) && (!ql || e.name.toLowerCase().includes(ql))).sort(inRecent ? (a, b) => (b.modified || 0) - (a.modified || 0) : cmp);
  const pickable = e => !(folderMode && e.kind !== "folder");
  const selE = visible.find(e => e.name === sel) || null;
  const curName = inRecent ? "Recent" : path.length ? path[path.length - 1] : rootLabel;

  const choose = e => { setSel(e.name); if (mode === "save" && e.kind !== "folder") setName(e.name); };
  const enter = e => {
    if (!e) return;
    if (e.kind === "folder") { go(inRecent && e.dir ? [...e.dir, e.name] : [...path, e.name]); return; }
    if (mode === "open" && onConfirm) onConfirm({ path: inRecent && e.dir ? e.dir : path, name: e.name, entry: e });
  };
  const saveName = () => { const n = name.trim(); return !n ? "" : saveExt && extOf(n) !== saveExt.replace(/^\./, "") ? n + "." + saveExt.replace(/^\./, "") : n; };
  const nameErr = mode === "save" && /[\/\\:]/.test(name) ? "Names can't contain / \\ or :" : null;
  const willReplace = mode === "save" && !nameErr && all.some(e => e.kind !== "folder" && e.name === saveName());
  const primary = () => {
    if (mode === "open") return enter(selE);
    if (mode === "folder") return onConfirm && onConfirm({ path: selE && selE.kind === "folder" && !inRecent ? [...path, selE.name] : path });
    if (selE && selE.kind === "folder" && document.activeElement === list.current) return enter(selE);
    if (saveName() && !nameErr && onConfirm) onConfirm({ path, name: saveName(), replaces: willReplace });
  };
  const primaryLabel = mode === "save" ? (willReplace ? "Replace" : "Save") : mode === "folder" ? "Choose" : selE && selE.kind === "folder" ? "Open folder" : "Open";
  const primaryOff = mode === "open" ? !selE : mode === "save" ? !saveName() || !!nameErr || inRecent : !!(inRecent && !selE) || !!error;
  const folderTarget = selE && selE.kind === "folder" && !inRecent ? [...path, selE.name] : path;

  const startPath = () => { setEditPath(inRecent ? rootLabel + "/" : [rootLabel, ...path].join("/")); setPathErr(null); };
  const commitPath = () => {
    const segs = editPath.trim().split("/").filter(Boolean);
    const p = segs[0] === rootLabel ? segs.slice(1) : segs;
    const r = fs(p);
    if (!Array.isArray(r) && r != null) { setPathErr(r.error || "No such folder"); return; }
    setEditPath(null); go(p);
  };
  const pinned = !inRecent && favs.some(f => samePath(f.path, path));
  const fixedHere = !inRecent && places.some(p => samePath(p.path, path));
  const unpin = p => { const n = favs.filter(f => !samePath(f.path, p)); setFavs(n); onFavouritesChange && onFavouritesChange(n); };
  const togglePin = () => { const n = pinned ? favs.filter(f => !samePath(f.path, path)) : [...favs, { path }]; setFavs(n); onFavouritesChange && onFavouritesChange(n); };
  const newDirErr = newDir != null && (all.some(e => e.name.toLowerCase() === newDir.trim().toLowerCase()) ? "Already exists" : /[\/\\:]/.test(newDir) ? "Can't contain / \\ or :" : null);
  const commitDir = () => { const n = newDir.trim(); if (!n || newDirErr) return; onCreateFolder && onCreateFolder(path, n); setNewDir(null); setSel(n); list.current && list.current.focus(); };

  const listKey = e => {
    const i = visible.findIndex(x => x.name === sel);
    const mv = j => { if (j < 0 || j >= visible.length) return; choose(visible[j]); const sp = list.current && list.current.querySelector("[data-fd-scroll]")?.parentElement; if (sp && view === "list") { const top = j * ROW; if (top < sp.scrollTop) sp.scrollTop = top; else if (top + ROW > sp.scrollTop + sp.clientHeight) sp.scrollTop = top + ROW - sp.clientHeight; } };
    const cols = view === "grid" ? Math.max(1, Math.floor(((list.current && list.current.clientWidth) || 400) / 92)) : 1;
    if (e.key === "ArrowDown") { e.preventDefault(); mv(i < 0 ? 0 : i + cols); }
    else if (e.key === "ArrowUp") { e.preventDefault(); if (e.metaKey || e.ctrlKey) up(); else mv(i < 0 ? 0 : i - cols); }
    else if (view === "grid" && e.key === "ArrowRight" && !e.altKey) { e.preventDefault(); mv(i + 1); }
    else if (view === "grid" && e.key === "ArrowLeft" && !e.altKey) { e.preventDefault(); mv(i - 1); }
    else if (e.key === "Enter") { e.preventDefault(); if (selE && selE.kind === "folder") enter(selE); else primary(); }
    else if (e.key === "Backspace") { e.preventDefault(); up(); }
    else if (e.key === "/" || ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "l")) { e.preventDefault(); startPath(); }
    else if (e.key.length === 1 && !e.metaKey && !e.ctrlKey && !e.altKey) {
      const t = Date.now(); ta.current.s = (t - ta.current.t < 700 ? ta.current.s : "") + e.key.toLowerCase(); ta.current.t = t;
      const j = visible.findIndex(x => x.name.toLowerCase().startsWith(ta.current.s)); if (j >= 0) mv(j);
    }
  };
  const surfaceKey = e => {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); if (editPath != null) { setEditPath(null); list.current && list.current.focus(); } else if (newDir != null) { setNewDir(null); list.current && list.current.focus(); } else onCancel && onCancel(); return; }
    if (e.altKey && e.key === "ArrowLeft") { e.preventDefault(); back(); }
    if (e.altKey && e.key === "ArrowRight") { e.preventDefault(); fwd(); }
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "l") { e.preventDefault(); startPath(); }
  };

  const fixed = [...(recent ? [{ label: "Recent files", glyph: "◷", recent: true }] : []), ...places];
  const favRows = favs.filter(f => !places.some(p => samePath(p.path, f.path))).map(f => ({ label: f.label || (f.path.length ? f.path[f.path.length - 1] : rootLabel), path: f.path, fav: true }));
  const sortBy = by => setSort(s => ({ by, dir: s.by === by ? -s.dir : 1 }));
  const head = (id, label, align) => <span onClick={() => !inRecent && sortBy(id)} style={{ padding: "5px 9px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.12em", textTransform: "uppercase", textAlign: align || "left",
    color: sort.by === id && !inRecent ? "var(--ink-menu)" : "var(--ink-body-2)", cursor: inRecent ? "default" : "pointer", textShadow: "0 -1px 0 rgba(0,0,0,0.6)", whiteSpace: "nowrap" }}>{label}{sort.by === id && !inRecent ? (sort.dir > 0 ? " ▾" : " ▴") : ""}</span>;
  const typeChips = types.length > 3 && !more ? types.slice(0, 3) : types;
  const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
  const rowBg = (on, h, z) => on ? (listFocus ? "var(--accent)" : "rgba(255,255,255,0.1)") : h ? "var(--row-hover)" : z % 2 ? "var(--row-zebra)" : "transparent";
  const onInk = on => on && listFocus;

  const state = loading ? "loading" : error ? "error" : !all.length && newDir == null ? "empty" : !visible.length && newDir == null ? "none" : null;
  const stateBox = state ? <div style={{ position: "absolute", inset: 0, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "6px", textAlign: "center", padding: "0 24px", pointerEvents: state === "loading" ? "none" : "auto" }}>
    {state === "loading" ? null : <>
      <span style={{ ...capStyle, color: state === "error" ? "var(--danger-hint)" : "var(--ink-caption)" }}>{state === "error" ? "Can't open " + curName : state === "empty" ? (inRecent ? "No recent files" : "Empty folder") : ql ? "No matches" : "Nothing to show"}</span>
      <span style={{ ...mono, color: "var(--ink-dim)", textWrap: "pretty" }}>{state === "error" ? error : state === "empty" ? (folderMode || inRecent ? "" : "Nothing in " + curName) : ql ? "for \u201c" + q.trim() + "\u201d in " + curName
        : off.length && types.length ? "All file types are toggled off" : otherFiles ? otherFiles + " other file" + (otherFiles > 1 ? "s" : "") + " · not ." + acc.join(" / .") : hiddenCount ? hiddenCount + " hidden" : ""}</span>
      {state === "none" && off.length && types.length ? <Button variant="ghost" onClick={() => setOff([])}>Show all types</Button> : state === "none" && !ql && hiddenCount && !hidden ? <Button variant="ghost" onClick={() => setHidden(true)}>Show hidden</Button> : null}
    </>}
  </div> : null;
  const dirInput = (style) => <input autoFocus value={newDir} spellCheck={false} onChange={e => setNewDir(e.target.value)} onFocus={e => e.target.select()}
    onKeyDown={e => { if (e.key === "Enter") { e.preventDefault(); commitDir(); } if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); setNewDir(null); list.current && list.current.focus(); } }}
    onBlur={() => { if (!newDirErr && newDir && newDir.trim()) commitDir(); else setNewDir(null); }} style={{ ...wellStyle({ focused: true, invalid: !!newDirErr }), height: "18px", padding: "0 5px", fontSize: "var(--text-menu)", ...style }} />;

  const surface = (
    <div role="dialog" aria-modal="true" aria-label={title} onKeyDown={surfaceKey} onMouseDown={e => e.stopPropagation()} style={{ width: width + "px", height: height + "px", maxWidth: "100%", maxHeight: "100%", display: "flex", flexDirection: "column", borderRadius: "var(--radius-panel)",
      background: "var(--surface-dialog)", backdropFilter: "blur(18px)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-sheet)", overflow: "hidden", color: "var(--ink-row)", fontFamily: "var(--font-sans)", fontSize: "11px" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "6px", padding: "9px 10px 9px 14px", borderBottom: "1px solid var(--rule)" }}>
        <span style={{ fontSize: "12.5px", fontWeight: 600, color: "var(--ink-value)", marginRight: "8px", whiteSpace: "nowrap" }}>{title || (mode === "save" ? "Save as" : mode === "folder" ? "Choose folder" : "Open")}</span>
        <IconKey glyph="‹" title="Back (⌥←)" disabled={!hist.back.length} onClick={back} />
        <IconKey glyph="›" title="Forward (⌥→)" disabled={!hist.fwd.length} onClick={fwd} />
        <IconKey glyph="↑" title="Enclosing folder (⌘↑)" disabled={inRecent || !path.length} onClick={up} />
        <div style={{ flex: 1, minWidth: 0 }}>
          {editPath != null ? <div style={{ position: "relative" }}>
            <input autoFocus value={editPath} spellCheck={false} onChange={e => { setEditPath(e.target.value); setPathErr(null); }} onFocus={e => e.target.select()}
              onKeyDown={e => { if (e.key === "Enter") { e.preventDefault(); commitPath(); } }} onBlur={() => !pathErr && setEditPath(null)}
              style={{ ...wellStyle({ focused: true, invalid: !!pathErr }), fontFamily: "var(--font-mono)", fontSize: "var(--text-dense)" }} />
            {pathErr ? <span style={{ position: "absolute", right: "8px", top: 0, height: FIELD_H, display: "flex", alignItems: "center", ...mono, color: "var(--danger-hint)", pointerEvents: "none" }}>{pathErr}</span> : null}
          </div> : <div onClick={e => { if (e.target === e.currentTarget) startPath(); }} title="Click empty space or press ⌘L to type a path" style={{ ...wellStyle({}), display: "flex", alignItems: "center", gap: "1px", padding: "0 4px", overflow: "hidden", cursor: "text" }}>
            {(inRecent ? [{ l: "Recent", p: null }] : [{ l: rootLabel, p: [] }, ...path.map((s, i) => ({ l: s, p: path.slice(0, i + 1) }))]).map((c, i, a) => {
              const last = i === a.length - 1;
              return <React.Fragment key={i}>
                <span onClick={() => !last && c.p && go(c.p)} onMouseEnter={() => setHov("c" + i)} onMouseLeave={() => setHov(null)} style={{ padding: "2px 5px", borderRadius: "var(--radius)", whiteSpace: "nowrap", cursor: last ? "text" : "pointer",
                  fontFamily: i === 0 && !inRecent ? "var(--font-mono)" : "var(--font-sans)", fontSize: "11px", flexShrink: last ? 0 : 1, minWidth: last ? "auto" : "14px", overflow: "hidden", textOverflow: "ellipsis",
                  background: hov === "c" + i && !last ? "rgba(255,255,255,0.09)" : "transparent", color: last ? "var(--ink-value)" : "var(--ink-glyph)", fontWeight: last ? 500 : 400 }}>{c.l}</span>
                {last ? null : <span style={{ fontSize: "10px", color: "var(--ink-disabled-glyph)", flex: "none" }}>›</span>}
              </React.Fragment>;
            })}
          </div>}
        </div>
        <IconKey glyph={pinned ? "star:fill" : "star"} held={pinned} title={fixedHere ? "Already in Places" : pinned ? "Unpin from Places" : "Pin to Places"} disabled={inRecent || fixedHere} onClick={togglePin} />
        <div style={{ width: "190px", flex: "none" }}><SearchField value={q} onChange={setQ} placeholder={"Filter " + curName} /></div>
        <div style={{ display: "flex", gap: "2px", padding: "2px", borderRadius: "var(--radius)", background: "rgba(0,0,0,0.4)", border: "1px solid var(--well-border)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)" }}>
          <IconKey glyph="≡" size={20} hollow held={view === "list"} title="List" onClick={() => setView("list")} />
          <IconKey glyph="▦" size={20} hollow held={view === "grid"} title="Grid" onClick={() => setView("grid")} />
        </div>
        <IconKey glyph="+" title="New folder (⇧⌘N)" disabled={inRecent || loading || !!error} onClick={() => { setNewDir("New folder"); setSel(null); }} />
      </div>
      <div style={{ flex: 1, minHeight: 0, display: "grid", gridTemplateColumns: "164px minmax(0,1fr) 204px" }}>
        <div style={{ borderRight: "1px solid var(--rule)", background: "rgba(0,0,0,0.16)", overflow: "auto", padding: "8px 0", display: "flex", flexDirection: "column" }}>
          <span style={{ ...capStyle, padding: "0 12px 4px" }}>Places</span>
          <div style={{ display: "flex", flexDirection: "column" }}>
            {[...fixed, ...(favRows.length ? [{ divider: true }] : []), ...favRows].map((p, pi) => { if (p.divider) return <span key="div" style={{ height: "1px", margin: "5px 12px", background: "rgba(0,0,0,0.4)", boxShadow: "0 1px 0 rgba(255,255,255,0.05)" }}></span>;
              const on = p.recent ? inRecent : !inRecent && samePath(p.path, path), h = hov === "p" + pi;
              return <div key={pi} onClick={() => p.recent ? (!inRecent && go(path, true)) : go(p.path)} onMouseEnter={() => setHov("p" + pi)} onMouseLeave={() => setHov(null)} title={p.fav ? [rootLabel, ...p.path].join("/") : undefined}
                style={{ display: "flex", alignItems: "center", gap: "7px", height: ROW + "px", margin: "0 5px", padding: "0 3px 0 7px", borderRadius: "var(--radius)", cursor: "default", userSelect: "none",
                  background: on ? "rgba(255,255,255,0.1)" : h ? "var(--row-hover)" : "transparent", boxShadow: on ? "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)" : "none" }}>
                {p.fav ? <span style={{ width: "15px", textAlign: "center", fontSize: "10px", color: on ? "var(--warn-meta)" : "oklch(0.78 0.1 85)", display: "flex", justifyContent: "center" }}><Icon name="star" weight="fill" size="var(--icon-row)" /></span>
                  : p.glyph ? <span style={{ width: "15px", textAlign: "center", fontSize: "11px", color: on ? "var(--accent-glyph)" : "var(--ink-muted)" }}>{renderGlyph(p.glyph)}</span> : <FolderGlyph size={12} />}
                <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-menu)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", color: on ? "var(--ink-max)" : "var(--ink-title)", fontWeight: on ? 500 : 400 }}>{p.label}</span>
                {p.fav && h ? <span onClick={e => { e.stopPropagation(); unpin(p.path); }} style={{ display: "flex", borderRadius: "var(--radius)", overflow: "hidden" }}><Key tone="ghost" size={16} pad="0" travel={1} title="Unpin">×</Key></span> : null}
              </div>; })}
            {!favRows.length ? <span style={{ ...mono, padding: "6px 12px 0", color: "var(--ink-disabled)", textWrap: "pretty" }}>The star key in the toolbar pins a folder here</span> : null}
          </div>
        </div>
        <div style={{ display: "flex", flexDirection: "column", minWidth: 0, minHeight: 0 }}>
          <div style={{ display: "flex", alignItems: "center", gap: "4px", minHeight: "30px", padding: "0 6px 0 10px", borderBottom: "1px solid rgba(0,0,0,0.35)", flexWrap: "wrap" }}>
            {folderMode ? <span style={{ ...mono, color: "var(--ink-dim)" }}>Folders only · files shown for context</span>
              : types.length === 0 ? <span style={{ ...mono, color: "var(--ink-dim)" }}>{loading || error ? "" : acc ? "No ." + acc.join(" / .") + " files here" : "No files here"}</span>
              : types.length === 1 ? <span style={{ ...mono, color: "var(--ink-dim)" }}>Showing <span style={{ color: "var(--ink-value)" }}>.{types[0]}</span> · {typeCount[types[0]]}</span>
              : <>{typeChips.map(t => <FilterChip key={t} on={!off.includes(t)} onChange={v => setOff(o => v ? o.filter(x => x !== t) : [...o, t])}>.{t}<span style={{ ...mono, fontSize: "9px", marginLeft: "5px", opacity: 0.7 }}>{typeCount[t]}</span></FilterChip>)}
                {types.length > 3 ? <FilterChip on={false} onChange={() => setMore(!more)}>{more ? "fewer" : "+" + (types.length - 3)}</FilterChip> : null}</>}
            <span style={{ flex: 1 }}></span>
            <Checkbox checked={hidden} onChange={setHidden} label={"Hidden" + (hiddenCount ? " · " + hiddenCount : "")} />
          </div>
          <div ref={list} tabIndex={0} onKeyDown={listKey} onFocus={() => setListFocus(true)} onBlur={() => setListFocus(false)} style={{ position: "relative", flex: 1, minHeight: 0, display: "flex", flexDirection: "column", outline: "none", background: "rgba(0,0,0,0.12)" }}>
            {view === "list" ? <div style={{ display: "grid", gridTemplateColumns: COLS, background: "linear-gradient(180deg, rgba(255,255,255,0.07), rgba(255,255,255,0.02))", borderBottom: "1px solid var(--rule)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)" }}>
              {head("name", "Name")}{head("modified", "Modified", "right")}{head("size", "Size", "right")}{inRecent ? head("kind", "Folder", "right") : head("kind", "Kind", "right")}
            </div> : null}
            <ScrollArea overlay height={0} style={{ height: "100%", flex: 1, border: "none", borderRadius: 0, background: "transparent", boxShadow: "none" }}>
              <div data-fd-scroll="" style={view === "grid" ? { display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(86px, 1fr))", gap: "4px", padding: "8px calc(8px + var(--scroll-gutter, 0px)) 8px 8px" } : null}>
                {loading ? Array.from({ length: 7 }, (_, i) => <div key={i} style={{ height: ROW + "px", display: "flex", alignItems: "center", gap: "8px", padding: "0 9px" }}>
                  <span style={{ width: "14px", height: "12px", borderRadius: "2px", background: "rgba(255,255,255,0.07)" }}></span><span style={{ width: 70 + (i * 37) % 90 + "px", height: "7px", borderRadius: "2px", background: "rgba(255,255,255,0.07)" }}></span></div>) : null}
                {newDir != null ? (view === "list" ? <div style={{ display: "grid", gridTemplateColumns: COLS, alignItems: "center", height: ROW + "px", background: "var(--row-hover)" }}>
                  <span style={{ display: "flex", alignItems: "center", gap: "7px", padding: "0 9px" }}><FolderGlyph size={14} />{dirInput({ flex: 1 })}</span>
                  <span style={{ ...mono, gridColumn: "2 / -1", padding: "0 9px", textAlign: "right", color: newDirErr ? "var(--danger-hint)" : "var(--ink-dim)" }}>{newDirErr || "↵ create · esc cancel"}</span>
                </div> : <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: "5px", padding: "6px 4px", borderRadius: "var(--radius)", background: "var(--row-hover)" }}>
                  <span style={{ height: "52px", display: "flex", alignItems: "center" }}><FolderGlyph size={40} /></span>{dirInput({ textAlign: "center" })}</div>) : null}
                {visible.map((e, i) => {
                  const on = e.name === sel && pickable(e), h = hov === "r" + i, dis = !pickable(e), ink = onInk(on), hid = isHidden(e);
                  const click = () => { if (!dis) choose(e); list.current && list.current.focus(); };
                  const dbl = () => { if (!dis) { if (e.kind === "folder") enter(e); else if (mode === "open") enter(e); else if (mode === "save") primary(); } };
                  if (view === "grid") return <div key={e.name + i} onMouseDown={click} onDoubleClick={dbl} onMouseEnter={() => setHov("r" + i)} onMouseLeave={() => setHov(null)} title={e.name}
                    style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: "5px", padding: "6px 4px 5px", borderRadius: "var(--radius)", cursor: "default", userSelect: "none", opacity: dis ? 0.4 : hid ? 0.55 : 1,
                      background: on ? (listFocus ? "var(--accent)" : "rgba(255,255,255,0.1)") : h && !dis ? "var(--row-hover)" : "transparent", boxShadow: on && listFocus ? "var(--row-select-inset)" : "none" }}>
                    <span style={{ height: "52px", display: "flex", alignItems: "center", justifyContent: "center" }}><EntryIcon e={e} size={e.thumb ? 52 : 40} on={ink} /></span>
                    <span style={{ width: "100%", fontSize: "10.5px", lineHeight: "13px", textAlign: "center", overflow: "hidden", display: "-webkit-box", WebkitLineClamp: 2, WebkitBoxOrient: "vertical", wordBreak: "break-word",
                      color: ink ? "var(--ink-on-accent)" : "var(--ink-row)", fontWeight: on ? 500 : 400 }}>{e.name}</span>
                  </div>;
                  const dim = ink ? "var(--ink-on-accent-2)" : "var(--ink-caption)";
                  return <div key={e.name + i} onMouseDown={click} onDoubleClick={dbl} onMouseEnter={() => setHov("r" + i)} onMouseLeave={() => setHov(null)} title={inRecent && e.dir ? [rootLabel, ...e.dir, e.name].join("/") : undefined}
                    style={{ display: "grid", gridTemplateColumns: COLS, alignItems: "center", height: ROW + "px", cursor: "default", userSelect: "none", opacity: dis ? 0.4 : hid ? 0.55 : 1, paddingRight: "var(--scroll-gutter, 0px)",
                      background: rowBg(on, h && !dis, i), boxShadow: on ? (listFocus ? "var(--row-select-inset)" : "inset 0 1px 0 rgba(255,255,255,0.08), inset 0 -1px 0 rgba(0,0,0,0.3)") : "none" }}>
                    <span style={{ display: "flex", alignItems: "center", gap: "7px", padding: "0 9px", minWidth: 0 }}><EntryIcon e={e} size={14} on={ink} />
                      <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-menu)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", color: ink ? "var(--ink-on-accent)" : on ? "var(--ink-max)" : "var(--ink-title)", fontWeight: on ? 500 : 400, textShadow: ink ? "none" : "var(--carve)" }}>{e.name}</span></span>
                    <span style={{ ...mono, padding: "0 9px", textAlign: "right", color: dim, whiteSpace: "nowrap" }}>{fmtDate(e.modified, now)}</span>
                    <span style={{ ...mono, padding: "0 9px", textAlign: "right", color: dim }}>{e.kind === "folder" ? (e.count != null ? e.count : "—") : fmtSize(e.size)}</span>
                    <span style={{ ...mono, padding: "0 9px", textAlign: "right", color: dim, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{inRecent ? (e.dir && e.dir.length ? e.dir[e.dir.length - 1] : rootLabel) : e.kind === "folder" ? "folder" : extOf(e.name) || "file"}</span>
                  </div>;
                })}
              </div>
            </ScrollArea>
            {stateBox}
          </div>
        </div>
        <Preview e={selE} curName={curName} count={all.length} hiddenCount={hiddenCount} shown={visible.length} now={now} inRecent={inRecent} rootLabel={rootLabel} />
      </div>
      <div style={{ display: "flex", alignItems: "center", gap: "8px", padding: "9px 12px", background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)" }}>
        {mode === "save" ? <>
          <span style={{ ...capStyle, color: "var(--ink-label)" }}>Name</span>
          <div style={{ position: "relative", width: "300px" }}>
            <input ref={nameRef} value={name} spellCheck={false} onChange={e => setName(e.target.value)} onFocus={() => setNameFocus(true)} onBlur={() => setNameFocus(false)}
              onKeyDown={e => { if (e.key === "Enter") { e.preventDefault(); primary(); } }} style={{ ...wellStyle({ focused: nameFocus, invalid: !!nameErr }), paddingRight: saveExt ? "44px" : "7px" }} />
            {saveExt && extOf(name) !== saveExt.replace(/^\./, "") ? <span style={{ position: "absolute", right: "8px", top: 0, height: FIELD_H, display: "flex", alignItems: "center", ...mono, color: "var(--ink-dim)", pointerEvents: "none" }}>.{saveExt.replace(/^\./, "")}</span> : null}
          </div>
          <span style={{ ...mono, color: nameErr ? "var(--danger-hint)" : willReplace ? "var(--warn-meta)" : "var(--ink-dim)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", minWidth: 0 }}>
            {nameErr || (willReplace ? "Replaces the existing file" : inRecent ? "Pick a folder to save into" : "in " + curName)}</span>
        </> : <span style={{ ...mono, color: "var(--ink-dim)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", minWidth: 0 }}>
          {mode === "folder" ? <>Choose <span style={{ color: "var(--ink-value)" }}>{[rootLabel, ...folderTarget].join("/")}</span></> : selE && selE.kind !== "folder" ? <span style={{ color: "var(--ink-value)" }}>{selE.name}</span>
            : visible.length + " item" + (visible.length === 1 ? "" : "s") + (hiddenCount && !hidden ? " · " + hiddenCount + " hidden" : "")}</span>}
        <span style={{ flex: 1 }}></span>
        <Button onClick={onCancel}>Cancel</Button>
        <Button variant={willReplace ? "danger" : "primary"} disabled={primaryOff} onClick={primary}>{primaryLabel}</Button>
      </div>
    </div>
  );
  return <div onMouseDown={() => {}} style={{ position: inline ? "absolute" : "fixed", inset: 0, zIndex: "var(--z-sheet)", display: "flex", alignItems: "center", justifyContent: "center", background: "rgba(4,6,8,0.45)", backdropFilter: "blur(3px)", padding: "12px" }}>{surface}</div>;
}

function Preview({ e, curName, count, hiddenCount, shown, now, inRecent, rootLabel }) {
  const row = (k, v) => <div key={k} style={{ display: "grid", gridTemplateColumns: "62px minmax(0,1fr)", gap: "6px", alignItems: "baseline" }}>
    <span style={{ ...capStyle, color: "var(--ink-label)" }}>{k}</span><span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-value)", wordBreak: "break-word" }}>{v}</span></div>;
  const rows = !e ? [row("Items", shown + (count !== shown ? " of " + count : "")), hiddenCount ? row("Hidden", hiddenCount) : null]
    : [row("Kind", e.kind === "folder" ? "Folder" : (extOf(e.name) || "file").toUpperCase() + " file"), e.kind === "folder" ? (e.count != null ? row("Items", e.count) : null) : row("Size", fmtSize(e.size)),
      row("Modified", fmtDate(e.modified, now)), inRecent && e.dir ? row("Where", [rootLabel, ...e.dir].join("/")) : null, ...(e.info || []).map(([k, v]) => row(k, v))];
  return (
    <div style={{ borderLeft: "1px solid var(--rule)", background: "rgba(0,0,0,0.16)", padding: "12px", display: "flex", flexDirection: "column", gap: "10px", minWidth: 0, overflow: "auto" }}>
      <div style={{ height: "132px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)" }}>
        {e ? <EntryIcon e={e} size={e.thumb ? 112 : 56} /> : <FolderGlyph size={48} />}
      </div>
      <span style={{ fontSize: "12px", fontWeight: 500, color: "var(--ink-max)", wordBreak: "break-word", lineHeight: 1.35 }}>{e ? e.name : curName}</span>
      <div style={{ display: "flex", flexDirection: "column", gap: "5px" }}>{rows}</div>
      {!e ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-disabled)", marginTop: "auto" }}>Select an item to preview</span> : null}
    </div>
  );
}
