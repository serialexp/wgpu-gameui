import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { FilterChip } from "../keys/FilterChip.jsx";
import { SearchField } from "../forms/SearchField.jsx";

const LEVELS = ["debug", "info", "warn", "error"];
const LV = {
  debug: { tag: "var(--ink-disabled)", msg: "var(--ink-glyph)", row: null },
  info: { tag: "var(--ink-caption)", msg: "var(--ink-cell)", row: null },
  warn: { tag: "var(--warn-meta)", msg: "var(--warn-banner-ink)", row: "var(--log-warn-row)" },
  error: { tag: "var(--danger-text)", msg: "var(--danger-soft-ink)", row: "var(--log-error-row)" },
};

function Hl({ text, q }) {
  if (!q) return text;
  const i = text.toLowerCase().indexOf(q.toLowerCase());
  if (i < 0) return text;
  return <>{text.slice(0, i)}<span style={{ color: "var(--accent-match)", textDecoration: "underline", textUnderlineOffset: "2px" }}>{text.slice(i, i + q.length)}</span>{text.slice(i + q.length)}</>;
}

// Log body for a bottom dock. Consecutive identical lines collapse into one with a ×n count.
// Follows the tail while scrolled to the bottom; scrolling up pauses and shows a "↓ n new" key.
// lines = [{ t, level: "debug"|"info"|"warn"|"error", msg, source?, detail? }]
export function Console({ lines = [], onClear, collapse = true, defaultLevels = { debug: false, info: true, warn: true, error: true }, height }) {
  const [lv, setLv] = React.useState(defaultLevels);
  const [q, setQ] = React.useState("");
  const [open, setOpen] = React.useState(null);
  const [hov, setHov] = React.useState(null);
  const [follow, setFollow] = React.useState(true);
  const [seen, setSeen] = React.useState(lines.length);
  const box = React.useRef(null);

  const counts = React.useMemo(() => { const c = { debug: 0, info: 0, warn: 0, error: 0 }; lines.forEach(l => { c[l.level] = (c[l.level] || 0) + 1; }); return c; }, [lines]);
  const rows = React.useMemo(() => {
    const out = [];
    lines.forEach((l, i) => {
      if (!lv[l.level]) return;
      if (q && !(l.msg + " " + (l.source || "")).toLowerCase().includes(q.toLowerCase())) return;
      const prev = out[out.length - 1];
      if (collapse && prev && prev.level === l.level && prev.msg === l.msg && prev.source === l.source) { prev.n++; prev.t = l.t; prev.last = i; return; }
      out.push({ ...l, n: 1, id: i, last: i });
    });
    return out;
  }, [lines, lv, q, collapse]);

  React.useLayoutEffect(() => { const b = box.current; if (b && follow) { b.scrollTop = b.scrollHeight; setSeen(lines.length); } }, [rows, follow]);
  const onScroll = () => { const b = box.current; const atEnd = b.scrollHeight - b.scrollTop - b.clientHeight < 4; if (atEnd !== follow) setFollow(atEnd); if (atEnd) setSeen(lines.length); };
  const fresh = follow ? 0 : Math.max(0, lines.length - seen);

  return (
    <div style={{ position: "relative", display: "flex", flexDirection: "column", height: height ? height + "px" : "100%", minHeight: 0, fontFamily: "var(--font-sans)" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "5px", padding: "4px 6px 4px 9px", flexShrink: 0, borderBottom: "1px solid rgba(0,0,0,0.5)", boxShadow: "var(--rule-hi)" }}>
        {LEVELS.map(k => <FilterChip key={k} on={lv[k]} onChange={v => setLv({ ...lv, [k]: v })}>{k}{counts[k] ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", marginLeft: "5px", opacity: 0.8 }}>{counts[k]}</span> : null}</FilterChip>)}
        <span style={{ flex: 1 }}></span>
        <span style={{ width: "170px" }}><SearchField value={q} onChange={setQ} placeholder="Filter messages" /></span>
        <Key tone="ghost" size={19} pad="0" title="Clear console" disabled={!lines.length} onClick={onClear}><Icon name="broom" size="var(--icon-key-sm)" /></Key>
      </div>
      <div ref={box} onScroll={onScroll} role="log" style={{ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "thin" }}>
        {rows.length === 0 ? (
          <div style={{ height: "100%", minHeight: "70px", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "6px", color: "var(--ink-dim)", fontSize: "11px" }}>
            <span style={{ display: "flex", color: "var(--ink-empty)" }}><Icon name="terminal-window" size="var(--icon-empty)" /></span>{lines.length ? "No messages match the filters" : "Console is empty"}
          </div>
        ) : rows.map((r, i) => {
          const s = LV[r.level] || LV.info, isOpen = open === r.id && r.detail, h = hov === r.id;
          return (
            <div key={r.id}>
              <div onMouseEnter={() => setHov(r.id)} onMouseLeave={() => setHov(null)} onClick={r.detail ? () => setOpen(isOpen ? null : r.id) : undefined}
                style={{ display: "flex", alignItems: "center", gap: "9px", height: "19px", padding: "0 9px", cursor: r.detail ? "pointer" : "default",
                  background: h ? "var(--row-hover)" : s.row || (i % 2 ? "var(--row-zebra)" : "transparent") }}>
                <span style={{ width: "8px", flex: "none", fontSize: "7px", color: "var(--ink-body-2)", display: "inline-block", transform: isOpen ? "none" : "rotate(-90deg)", visibility: r.detail ? "visible" : "hidden" }}>▾</span>
                <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-dim)" }}>{r.t}</span>
                <span style={{ flex: "none", width: "34px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.08em", textTransform: "uppercase", color: s.tag }}>{r.level}</span>
                <span style={{ flex: 1, minWidth: 0, fontFamily: "var(--font-mono)", fontSize: "10.5px", color: s.msg, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}><Hl text={r.msg} q={q} /></span>
                {r.n > 1 ? <span style={{ flex: "none", padding: "0 5px", borderRadius: "var(--radius-pill)", background: "rgba(0,0,0,0.45)", boxShadow: "var(--chip-inset-neutral)", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-chip)" }}>×{r.n}</span> : null}
                {r.source ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-caption)" }}>{r.source}</span> : null}
              </div>
              {isOpen ? (
                <pre style={{ margin: "2px 9px 5px 26px", padding: "6px 8px", borderRadius: "var(--radius)", background: "var(--well)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset-row)",
                  fontFamily: "var(--font-mono)", fontSize: "10px", lineHeight: 1.55, color: "var(--ink-glyph)", whiteSpace: "pre-wrap", userSelect: "text" }}>{r.detail}</pre>
              ) : null}
            </div>
          );
        })}
      </div>
      {!follow ? (
        <span style={{ position: "absolute", right: "14px", bottom: "8px" }}>
          <Key tone={fresh ? "accent" : "default"} pad="2px 8px" fontSize={10} onClick={() => { setFollow(true); }}>{fresh ? "↓ " + fresh + " new" : "↓ latest"}</Key>
        </span>
      ) : null}
    </div>
  );
}
