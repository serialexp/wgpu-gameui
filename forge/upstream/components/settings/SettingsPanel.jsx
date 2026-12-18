import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { DockPanel } from "../chrome/DockPanel.jsx";
import { SearchField } from "../forms/SearchField.jsx";
import { SettingRow, SettingsHost, browseOpts, segsPath } from "./SettingRow.jsx";
import { SettingSection } from "./SettingList.jsx";
import { FileDialog } from "../dialogs/FileDialog.jsx";
import { useFocusRing, ringStyle } from "../layout/focus.js";

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const val = (s, values) => values[s.key] === undefined ? s.default : values[s.key];
const isChanged = (s, values) => !same(val(s, values), s.default);
const allSettings = p => (p.sections || []).flatMap(x => x.settings);
const hits = (s, q) => (s.label + " " + (s.description || "") + " " + (s.keywords || []).join(" ") + " " + s.key).toLowerCase().includes(q);
// A custom page reports its own changed count; a schema page counts its rows.
const pageChanged = (p, values) => p.changed != null ? p.changed : allSettings(p).filter(s => isChanged(s, values)).length;
const BADGE_INK = { changed: "var(--accent-dirty)", match: "var(--accent-match)", danger: "var(--danger-hint)", warn: "var(--warn-soft-ink)", muted: "var(--ink-muted)" };

function Nav({ pages, value, onChange, values, counts }) {
  const [ring, fp] = useFocusRing();
  const [hov, setHov] = React.useState(null);
  const refs = React.useRef({});
  const key = (e, i) => {
    const d = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = pages[Math.max(0, Math.min(pages.length - 1, i + d))];
    onChange(n.id); refs.current[n.id] && refs.current[n.id].focus();
  };
  return (
    <div role="tablist" aria-orientation="vertical" style={{ display: "flex", flexDirection: "column", gap: "1px" }}>
      {pages.map((p, i) => {
        const a = p.id === value, h = hov === p.id;
        // Search hits show their count; otherwise a page's own badge (e.g. "1 down") wins over its changed count.
        const n = counts ? counts[p.id] : p.badge != null && p.badge !== "" ? p.badge : pageChanged(p, values);
        const ink = counts ? BADGE_INK.match : p.badge != null && p.badge !== "" ? BADGE_INK[p.badgeTone || "muted"] || BADGE_INK.muted : BADGE_INK.changed;
        return (
          <span key={p.id} ref={el => { refs.current[p.id] = el; }} role="tab" aria-selected={a} tabIndex={a ? 0 : -1} onKeyDown={e => key(e, i)} {...fp}
            onClick={() => onChange(p.id)} onMouseEnter={() => setHov(p.id)} onMouseLeave={() => setHov(null)}
            style={{ display: "flex", alignItems: "center", gap: "7px", height: "22px", padding: "0 7px", boxSizing: "border-box", borderRadius: "var(--radius)", cursor: "pointer", userSelect: "none", fontSize: "11px",
              background: a ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.05))" : h ? "var(--row-hover)" : "transparent",
              border: "1px solid " + (a ? "rgba(0,0,0,0.5)" : "transparent"), boxShadow: a ? "var(--tab-active-inset)" : "none",
              color: a ? "var(--ink-max)" : "var(--ink-tab)", textShadow: "var(--carve)", ...ringStyle(ring && a, "inset") }}>
            {p.glyph ? <span style={{ width: "11px", flex: "none", textAlign: "center", fontSize: "10px", color: a ? "var(--ink-icon)" : "var(--ink-caption)" }}>{renderGlyph(p.glyph)}</span> : null}
            <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{p.label}</span>
            {n ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "9px", color: ink }}>{n}</span> : null}
          </span>
        );
      })}
    </div>
  );
}

const PageHead = ({ label, restoreOff, onRestore, restoreTitle }) => (
  <div style={{ display: "flex", alignItems: "center", gap: "8px", height: "30px", paddingTop: "4px" }}>
    <span style={{ fontSize: "11.5px", fontWeight: 600, color: "var(--ink-title)", textShadow: "var(--carve)" }}>{label}</span>
    {onRestore ? <span style={{ marginLeft: "auto" }}><Key tone="ghost" pad="2px 8px" fontSize={10.5} disabled={restoreOff} title={restoreTitle} onClick={onRestore}>Restore Defaults</Key></span> : null}
  </div>
);

// Typed settings window body: tabs across the top (DockPanel header), pages as vertical tabs
// on the left, sections of SettingRows on the right. Search spans every tab.
// A page may instead carry `content` — its own body (a SettingList, a status readout) — and report
// `changed`, `onRestore`, `badge` and `search` itself, so lists that are not typed rows live in the same window.
export function SettingsPanel({ schema = [], values = {}, onChange, tab: tabProp, onTab, page: pageProp, onPage, query: queryProp, onQuery, onClose, file, frameless = false,
  width = 640, height = 460, navWidth = 158, fs, rootLabel = "~", places, favourites, onFavouritesChange }) {
  const [browsing, setBrowsing] = React.useState(null);
  const host = React.useMemo(() => ({ canBrowse: !!fs, browse: (s, value, onPick) => setBrowsing({ s, value, onPick }) }), [fs]);
  const [tabS, setTabS] = React.useState(schema[0] && schema[0].id);
  const tab = tabProp ?? tabS;
  const setTab = id => { setTabS(id); onTab && onTab(id); };
  const cur = schema.find(t => t.id === tab) || schema[0];
  const [pageBy, setPageBy] = React.useState({});
  const pageId = (pageProp && pageProp[tab]) || pageBy[tab] || (cur && cur.pages[0] && cur.pages[0].id);
  const page = cur && (cur.pages.find(p => p.id === pageId) || cur.pages[0]);
  const setPage = (t, p) => { setPageBy(x => ({ ...x, [t]: p })); onPage && onPage(t, p); };
  const [qS, setQS] = React.useState("");
  const q = queryProp ?? qS;
  const setQ = v => { setQS(v); onQuery && onQuery(v); };
  const Q = q.trim().toLowerCase();
  // Handed to custom pages: jump anywhere (clears the search), and the live query.
  const go = (t, p) => { setQ(""); setTab(t); if (p) setPage(t, p); };
  const ctx = { go, query: Q, values, onChange };

  const results = (() => {
    if (!Q) return null;
    const out = [];
    schema.forEach(t => t.pages.forEach(p => {
      if (p.content != null) {
        const r = p.search ? p.search(Q, ctx) : null;
        if (r && r.count) { out.push({ tab: t, page: p, count: r.count, content: r.content }); return; }
        if ((p.label + " " + (p.keywords || []).join(" ")).toLowerCase().includes(Q))
          out.push({ tab: t, page: p, count: 1, content: <div style={{ display: "flex", justifyContent: "flex-end", paddingTop: "6px" }}><Key tone="ghost" pad="2px 8px" fontSize={10.5} onClick={() => go(t.id, p.id)}>{"Open " + p.label + " ›"}</Key></div> });
        return;
      }
      const ss = allSettings(p).filter(s => hits(s, Q)); if (ss.length) out.push({ tab: t, page: p, count: ss.length, settings: ss });
    }));
    return out;
  })();

  const everything = schema.flatMap(t => t.pages);
  const changedAll = everything.reduce((a, p) => a + pageChanged(p, values), 0);
  const custom = page && page.content != null;
  const rowsChanged = page && !custom ? allSettings(page).filter(s => isChanged(s, values)) : [];
  const set = (k, v) => onChange && onChange(k, v);
  const tabs = schema.map(t => {
    const n = t.pages.reduce((a, p) => a + pageChanged(p, values), 0);
    return { id: t.id, label: <span style={{ display: "flex", alignItems: "center", gap: "5px" }}>{t.label}{n ? <span style={{ width: "4px", height: "4px", borderRadius: "2px", background: "var(--accent-dirty)" }}></span> : null}</span> };
  });
  const footFile = !Q && page && page.file ? page.file : file;
  const body = c => typeof c === "function" ? c(ctx) : c;

  return (
    <SettingsHost.Provider value={host}>
    <div style={{ position: "relative", display: "flex", flexDirection: "column", fontFamily: "var(--font-sans)", overflow: "hidden",
      ...(frameless ? { flex: 1, width: "100%", height: "100%", minHeight: 0 } : { width: width + "px", maxWidth: "100%", height: height + "px", borderRadius: "var(--radius-panel)", border: "1px solid var(--rule)", boxShadow: "var(--shadow-inspector)" }) }}>
      <DockPanel tabs={tabs} value={Q ? null : tab} onTab={id => { setQ(""); setTab(id); }} onClose={onClose} style={{ flex: 1, background: "var(--surface-dock-opaque)" }}>
        <div style={{ display: "grid", gridTemplateColumns: navWidth + "px minmax(0, 1fr)", height: "100%" }}>
          <div style={{ display: "flex", flexDirection: "column", gap: "8px", padding: "8px 6px", background: "rgba(0,0,0,0.18)", borderRight: "1px solid rgba(0,0,0,0.55)", boxShadow: "1px 0 0 rgba(255,255,255,0.03)", minHeight: 0, overflowY: "auto", scrollbarWidth: "none" }}>
            <SearchField value={q} onChange={setQ} placeholder="Search settings" />
            {results ? (
              results.length ? <Nav pages={results.map(r => ({ id: r.tab.id + "/" + r.page.id, label: r.page.label, glyph: r.page.glyph }))} counts={Object.fromEntries(results.map(r => [r.tab.id + "/" + r.page.id, r.count]))}
                value={null} onChange={id => { const [t, p] = id.split("/"); go(t, p); }} values={values} /> : null
            ) : cur ? <Nav pages={cur.pages} value={page && page.id} onChange={id => setPage(tab, id)} values={values} /> : null}
          </div>
          <div style={{ minHeight: 0, overflowY: "auto", scrollbarWidth: "thin", padding: "4px 14px 14px 22px" }}>
            {results ? (
              results.length ? (
                <>
                  <div style={{ paddingTop: "8px", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-muted)" }}>{(n => n === 1 ? "1 setting matches" : n + " settings match")(results.reduce((a, r) => a + r.count, 0))} “{q.trim()}”</div>
                  {results.map(r => <SettingSection key={r.tab.id + r.page.id} title={r.tab.label + "  ›  " + r.page.label}>
                    {r.settings ? r.settings.map(s => <SettingRow key={s.key} setting={s} value={values[s.key]} onChange={set} highlight={q.trim()} />) : r.content}
                  </SettingSection>)}
                </>
              ) : (
                <div style={{ height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "6px", color: "var(--ink-dim)", fontSize: "11px" }}>
                  <span style={{ fontSize: "20px", color: "var(--ink-empty)" }}>⌕</span>No settings match “{q.trim()}”
                </div>
              )
            ) : page ? (
              custom ? (
                <>
                  <PageHead label={page.label} onRestore={page.onRestore} restoreTitle={page.restoreTitle} restoreOff={page.restoreOff != null ? page.restoreOff : !pageChanged(page, values)} />
                  {body(page.content)}
                </>
              ) : (
                <>
                  <PageHead label={page.label} restoreOff={!rowsChanged.length} onRestore={() => rowsChanged.forEach(s => set(s.key, s.default))} />
                  {page.sections.map(sec => <SettingSection key={sec.title} title={sec.title} action={sec.action}>{sec.settings.map(s => <SettingRow key={s.key} setting={s} value={values[s.key]} onChange={set} />)}</SettingSection>)}
                </>
              )
            ) : null}
          </div>
        </div>
      </DockPanel>
      <div style={{ display: "flex", alignItems: "center", gap: "10px", height: "24px", padding: "0 10px", flexShrink: 0, background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-muted)" }}>
        <span>{changedAll ? changedAll + " changed from default" : "all defaults"}</span>
        {footFile ? <span style={{ marginLeft: "auto", color: "var(--ink-dim)", minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{/^(saved|kept) /.test(footFile) ? footFile : "saved to " + footFile}</span> : null}
      </div>
      {browsing && fs ? <FileDialog inline {...browseOpts(browsing.s, browsing.value)} fs={fs} rootLabel={rootLabel} places={places} favourites={favourites} onFavouritesChange={onFavouritesChange}
        width={Math.min(820, (frameless ? 820 : width) - 24)} height={Math.min(520, (frameless ? 520 : height) - 24)}
        onConfirm={r => { const b = browsing; setBrowsing(null); b.onPick(segsPath([...r.path, r.name], rootLabel)); }} onCancel={() => setBrowsing(null)} /> : null}
    </div>
    </SettingsHost.Provider>
  );
}
