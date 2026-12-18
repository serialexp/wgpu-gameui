import React from "react";
import { Key } from "../keys/Key.jsx";
import { Keycap } from "../keys/Keycap.jsx";
import { Switch } from "../forms/Switch.jsx";
import { NumberField } from "../forms/NumberField.jsx";
import { Slider } from "../forms/Slider.jsx";
import { Dropdown } from "../forms/Dropdown.jsx";
import { TextField } from "../forms/TextField.jsx";
import { SegmentedTabs } from "../layout/SegmentedTabs.jsx";
import { Popover } from "../layout/Popover.jsx";
import { ColorPicker } from "../editors/ColorPicker.jsx";
import { FileDialog } from "../dialogs/FileDialog.jsx";
import { useFocusRing, ringStyle, isActivate } from "../layout/focus.js";

// SettingsPanel provides { browse(setting, value, onPick) } so the FileDialog opens over the whole panel.
export const SettingsHost = React.createContext(null);

const hexHsv = hex => {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim()); if (!m) return null;
  const n = parseInt(m[1], 16), r = (n >> 16 & 255) / 255, g = (n >> 8 & 255) / 255, b = (n & 255) / 255;
  const mx = Math.max(r, g, b), d = mx - Math.min(r, g, b);
  const h = d === 0 ? 0 : mx === r ? ((g - b) / d + 6) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: h * 60, s: mx ? d / mx : 0, v: mx };
};
const hsvHex = ({ h, s, v }) => {
  const f = n => { const k = (n + h / 60) % 6; return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255).toString(16).padStart(2, "0"); };
  return ("#" + f(5) + f(3) + f(1)).toLowerCase();
};

// "~/.forge/backups" ⇄ [".forge", "backups"] under the dialog root.
export const pathSegs = str => String(str || "").trim().replace(/^~\/?|^\/+/, "").split("/").filter(Boolean);
export const segsPath = (segs, rootLabel = "~") => (rootLabel === "~" ? "~/" : "/") + segs.filter(Boolean).join("/");
export function browseOpts(s, value) {
  const segs = pathSegs(value), kind = s.pathKind || "folder";
  return kind === "folder" ? { mode: "folder", initialPath: segs, title: s.label } : { mode: "open", initialPath: segs.slice(0, -1), defaultName: segs[segs.length - 1] || "", accept: s.accept, title: s.label };
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const MOD = { Control: "Ctrl", Shift: "⇧", Alt: "Alt", Meta: "⌘" };

function KeyBind({ value = [], onChange }) {
  const [rec, setRec] = React.useState(false);
  React.useEffect(() => {
    if (!rec) return;
    const k = e => {
      e.preventDefault(); e.stopPropagation();
      if (e.key === "Escape") { setRec(false); return; }
      if (MOD[e.key]) return;
      const combo = [];
      if (e.ctrlKey) combo.push("Ctrl"); if (e.altKey) combo.push("Alt"); if (e.shiftKey) combo.push("⇧"); if (e.metaKey) combo.push("⌘");
      combo.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
      onChange && onChange(combo); setRec(false);
    };
    window.addEventListener("keydown", k, true);
    return () => window.removeEventListener("keydown", k, true);
  }, [rec]);
  return (
    <span onClick={() => setRec(!rec)} tabIndex={0} role="button" onKeyDown={e => { if (!rec && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); setRec(true); } }}
      style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: "6px", height: "var(--h-panel-row)", padding: "0 4px 0 7px", boxSizing: "border-box", borderRadius: "var(--radius)", cursor: "pointer", outline: "none",
        background: rec ? "var(--well-focus)" : "var(--well)", border: "1px solid " + (rec ? "var(--accent)" : "var(--well-border)"), boxShadow: rec ? "var(--well-inset-row), 0 0 0 2px var(--accent-ring)" : "var(--well-inset-row)" }}>
      {rec ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--accent-tick)" }}>press keys · esc cancels</span>
        : value.length ? <Keycap keys={value} /> : <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-disabled)" }}>unbound</span>}
    </span>
  );
}

function Path({ s, value, onChange, fsOpts }) {
  const host = React.useContext(SettingsHost);
  const [open, setOpen] = React.useState(false);
  const fs = fsOpts && fsOpts.fs;
  const can = !!(host && host.canBrowse) || !!fs;
  const browse = () => host && host.canBrowse ? host.browse(s, value, onChange) : setOpen(true);
  return (
    <span style={{ display: "flex", gap: "4px", alignItems: "stretch" }}>
      <span style={{ flex: 1, minWidth: 0 }}><TextField mono value={value} placeholder={s.placeholder} onChange={onChange} /></span>
      <Key pad="0 7px" title={can ? (s.pathKind === "file" ? "Choose file…" : "Choose folder…") : "No file system connected"} disabled={!can} onClick={browse}>…</Key>
      {open && fs ? <FileDialog {...browseOpts(s, value)} fs={fs} rootLabel={fsOpts.rootLabel} places={fsOpts.places}
        onConfirm={r => { setOpen(false); onChange && onChange(segsPath([...r.path, r.name], fsOpts.rootLabel)); }} onCancel={() => setOpen(false)} /> : null}
    </span>
  );
}

function Color({ label, value = "#000000", onChange }) {
  const [open, setOpen] = React.useState(false);
  const [hsv, setHsv] = React.useState(null);
  const [ring, fp] = useFocusRing();
  const wrap = React.useRef(null), sw = React.useRef(null), pop = React.useRef(null);
  const show = () => { setHsv(hexHsv(value) || { h: 0, s: 0, v: 0 }); setOpen(true); };
  const close = refocus => { setOpen(false); if (refocus && sw.current) sw.current.focus(); };
  React.useEffect(() => {
    if (!open) return;
    const down = e => { if (wrap.current && !wrap.current.contains(e.target)) close(false); };
    const key = e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(true); } };
    document.addEventListener("mousedown", down); window.addEventListener("keydown", key, true);
    // Reveal the sheet if it opened past the bottom of the scrolling page.
    const el = pop.current; let sc = el && el.parentElement;
    while (sc && !/(auto|scroll)/.test(getComputedStyle(sc).overflowY)) sc = sc.parentElement;
    if (el && sc) { const over = el.getBoundingClientRect().bottom + 8 - sc.getBoundingClientRect().bottom; if (over > 0) sc.scrollTop += over; }
    return () => { document.removeEventListener("mousedown", down); window.removeEventListener("keydown", key, true); };
  }, [open]);
  React.useEffect(() => { if (open && hsv && hexHsv(value) && hsvHex(hsv) !== String(value).toLowerCase()) setHsv(hexHsv(value)); }, [value]);
  return (
    <span ref={wrap} style={{ position: "relative", display: "flex", gap: "5px", alignItems: "center" }}>
      <span ref={sw} role="button" tabIndex={0} aria-label={"Pick " + (label || "colour")} aria-expanded={open} title="Pick colour" {...fp}
        onClick={() => open ? close(false) : show()} onKeyDown={e => { if (isActivate(e)) { e.preventDefault(); open ? close(true) : show(); } }}
        style={{ flex: "none", width: "22px", height: "var(--h-panel-row)", boxSizing: "border-box", borderRadius: "var(--radius)", cursor: "pointer", background: value,
          border: "1px solid " + (open ? "var(--accent)" : "var(--edge-hard)"), boxShadow: "inset 0 1px 0 rgba(255,255,255,0.2)" + (open ? ", 0 0 0 2px var(--accent-ring)" : ""), ...ringStyle(ring && !open) }}></span>
      <span style={{ flex: 1, minWidth: 0 }}><TextField mono value={value} onChange={onChange} /></span>
      {open && hsv ? (
        <span ref={pop} style={{ position: "absolute", top: "calc(100% + 7px)", left: "-95px", zIndex: "var(--z-sheet)" }}>
          <Popover title={label} onClose={() => close(true)}>
            <ColorPicker value={hsv} onChange={x => { setHsv(x); onChange && onChange(hsvHex(x)); }} />
          </Popover>
        </span>
      ) : null}
    </span>
  );
}

export function renderControl(s, value, set, fsOpts) {
  switch (s.type) {
    case "toggle": return <span style={{ display: "flex", justifyContent: "flex-end" }}><Switch on={!!value} onChange={set} /></span>;
    case "number": return <NumberField value={value} step={s.step ?? 1} min={s.min} max={s.max} precision={s.precision ?? 0} unit={s.unit} onChange={set} />;
    case "slider": {
      const lo = s.min ?? 0, hi = s.max ?? 1, t = (value - lo) / (hi - lo);
      return (
        <span style={{ display: "flex", alignItems: "center", gap: "8px" }}>
          <span style={{ flex: 1 }}><Slider value={t} onChange={v => set(+(lo + v * (hi - lo)).toFixed(s.precision ?? 2))} /></span>
          <span style={{ width: "40px", textAlign: "right", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-value)" }}>{Number(value).toFixed(s.precision ?? 2)}{s.unit ? <span style={{ color: "var(--ink-dim)", marginLeft: "2px" }}>{s.unit}</span> : null}</span>
        </span>
      );
    }
    case "enum": return <Dropdown options={s.options} value={value} onChange={set} />;
    case "choice": return <SegmentedTabs tabs={s.options.map(o => typeof o === "string" ? { id: o, label: o } : { id: o.value, label: o.label || o.value })} value={value} onChange={set} />;
    case "path": return <Path s={s} value={value} onChange={set} fsOpts={fsOpts} />;
    case "color": return <Color label={s.label} value={value} onChange={set} />;
    case "keybind": return <KeyBind value={value} onChange={set} />;
    default: return <TextField value={value} mono={s.mono} placeholder={s.placeholder} onChange={set} />;
  }
}

// One typed setting: label + description left, control right, reset key when changed from default.
export function SettingRow({ setting: s, value, onChange, highlight, controlWidth = 200, fs, rootLabel = "~", places }) {
  const v = value === undefined ? s.default : value;
  const changed = !same(v, s.default);
  const off = !!s.disabled;
  const label = highlight && s.label.toLowerCase().includes(highlight.toLowerCase())
    ? (() => { const i = s.label.toLowerCase().indexOf(highlight.toLowerCase()); return <>{s.label.slice(0, i)}<span style={{ color: "var(--accent-match)" }}>{s.label.slice(i, i + highlight.length)}</span>{s.label.slice(i + highlight.length)}</>; })()
    : s.label;
  return (
    <div title={off && s.reason ? s.reason : undefined} style={{ display: "grid", gridTemplateColumns: "minmax(0, 1fr) " + controlWidth + "px 18px", gap: "12px", alignItems: "start", padding: "8px 0", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.35)", opacity: off ? 0.45 : 1, pointerEvents: off ? "none" : undefined }}>
      <div style={{ display: "flex", flexDirection: "column", gap: "3px", minWidth: 0, paddingTop: "3px" }}>
        <span style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "11px", color: changed ? "var(--ink-emph)" : "var(--ink-row)", textShadow: "var(--carve)" }}>
          {changed ? <span title="Changed from default" style={{ flex: "none", width: "5px", height: "5px", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 5px var(--accent-glow)", marginLeft: "-11px" }}></span> : null}
          <span style={{ minWidth: 0 }}>{label}</span>
          {s.restart ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "8.5px", letterSpacing: "0.1em", textTransform: "uppercase", color: "var(--warn-meta)" }}>restart</span> : null}
        </span>
        {s.description ? <span style={{ fontSize: "10.5px", lineHeight: 1.45, color: "var(--ink-muted)", textWrap: "pretty" }}>{s.description}</span> : null}
      </div>
      <div style={{ minWidth: 0 }}>{renderControl(s, v, x => onChange && onChange(s.key, x), { fs, rootLabel, places })}</div>
      <span style={{ paddingTop: "2px", visibility: changed ? "visible" : "hidden" }}>
        <Key tone="ghost" size={17} pad="0" fontSize={10} title={"Reset to " + (Array.isArray(s.default) ? s.default.join(" ") : String(s.default))} onClick={() => onChange && onChange(s.key, s.default)}>↺</Key>
      </span>
    </div>
  );
}
