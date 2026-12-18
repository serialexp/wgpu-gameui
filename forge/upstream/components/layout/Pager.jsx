import React from "react";

// Ends pinned; a fixed-width window around the current page so the strip never reflows.
// Gaps are engraved, not raised — clicking one jumps a window.
function cells(page, count) {
  if (count <= 7) return Array.from({ length: count }, (_, i) => ({ n: i + 1 }));
  const lo = Math.max(2, Math.min(page - 1, count - 4)), hi = Math.min(count - 1, Math.max(page + 1, 5));
  const out = [{ n: 1 }];
  if (lo > 2) out.push({ gap: Math.max(1, lo - 3) });
  for (let n = lo; n <= hi; n++) out.push({ n });
  if (hi < count - 1) out.push({ gap: Math.min(count, hi + 3) });
  out.push({ n: count });
  return out;
}

function Seg({ label, held, onClick, width, engraved, first }) {
  const [h, setH] = React.useState(false);
  const [d, setD] = React.useState(false);
  const p = held || d;
  return (
    <span onClick={onClick} onMouseEnter={() => setH(true)} onMouseLeave={() => { setH(false); setD(false); }} onMouseDown={() => setD(true)} onMouseUp={() => setD(false)}
      style={{ display: "flex", alignItems: "center", justifyContent: "center", minWidth: width || "22px", height: "22px", padding: "0 6px", boxSizing: "border-box", cursor: "pointer", userSelect: "none",
        fontFamily: "var(--font-mono)", fontSize: "10px", borderLeft: first ? "none" : "1px solid rgba(0,0,0,0.55)", textShadow: "var(--carve)",
        background: engraved ? "rgba(0,0,0,0.3)" : held ? "linear-gradient(180deg, var(--accent-key-pressed-top), var(--accent-key-pressed-bottom))" : p ? "var(--key-face-pressed)" : h ? "var(--key-face-hover)" : "var(--key-face)",
        boxShadow: engraved ? "inset 0 1px 3px rgba(0,0,0,0.5)" : held ? "inset 0 2px 3px rgba(0,0,0,0.3)" : p ? "var(--key-inset-pressed)" : h ? "var(--key-inset-hover)" : "var(--key-inset)",
        color: held ? "var(--ink-on-accent-key)" : engraved ? "var(--ink-caption)" : h ? "var(--ink-max)" : "var(--ink-emph)", fontWeight: held ? 600 : 400 }}>{label}</span>
  );
}

export function Pager({ page = 1, count = 1, onChange }) {
  const set = n => onChange && onChange(Math.max(1, Math.min(count, n)));
  const w = String(count).length * 7 + 12 + "px";
  return (
    <span style={{ display: "inline-flex", alignItems: "stretch", borderRadius: "var(--radius)", overflow: "hidden", border: "1px solid var(--well-border)", boxShadow: "0 1px 0 rgba(255,255,255,0.06), 0 2px 3px rgba(0,0,0,0.4)" }}>
      <Seg first label="◀" onClick={() => set(page - 1)} />
      {cells(page, count).map((c, i) => c.gap != null
        ? <Seg key={"g" + i} engraved label="···" width={w} onClick={() => set(c.gap)} />
        : <Seg key={c.n} label={String(c.n)} width={w} held={c.n === page} onClick={() => set(c.n)} />)}
      <Seg label="▶" onClick={() => set(page + 1)} />
    </span>
  );
}
