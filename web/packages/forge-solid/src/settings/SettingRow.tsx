// Port of components/settings/SettingRow.jsx (Forge DS snapshot 1797569150-6948).
//
// One typed setting: label + description left, control right, reset key when changed from default.
//
// Deviation: `renderControl(s, value, set, fsOpts)` takes `value` as an accessor. React re-renders
// the control with each new value; Solid would rebuild it, so a text setting would lose its focus on
// every keystroke. The control is built once per setting and reads the value through the accessor.

import {
  type Accessor,
  createContext,
  createEffect,
  createMemo,
  createSignal,
  type JSX,
  mergeProps,
  on,
  onCleanup,
  Show,
  untrack,
  useContext,
} from "solid-js";
import { FileDialog, type FileListing, type FilePlace } from "../dialogs/FileDialog.tsx";
import { ColorPicker, type Hsv } from "../editors/ColorPicker.tsx";
import { sx } from "../foundation/sx.ts";
import type { DropdownOption } from "../forms/Dropdown.tsx";
import { Dropdown } from "../forms/Dropdown.tsx";
import { NumberField } from "../forms/NumberField.tsx";
import { Slider } from "../forms/Slider.tsx";
import { Switch } from "../forms/Switch.tsx";
import { TextField } from "../forms/TextField.tsx";
import { Key } from "../keys/Key.tsx";
import { Keycap } from "../keys/Keycap.tsx";
import { isActivate, ringStyle, useFocusRing } from "../layout/focus.ts";
import { Popover } from "../layout/Popover.tsx";
import { SegmentedTabs } from "../layout/SegmentedTabs.tsx";

export type SettingType = "toggle" | "number" | "slider" | "enum" | "choice" | "text" | "path" | "color" | "keybind";

export interface Setting {
  /** Stable id, e.g. "viewport.fov" — the key in the values object. */
  key: string;
  label: string;
  description?: string;
  type: SettingType;
  // biome-ignore lint/suspicious/noExplicitAny: a setting's value type follows its `type`.
  default: any;
  /** enum → Dropdown options; choice → SegmentedTabs (≤ 3 options). */
  options?: (string | DropdownOption)[];
  unit?: string;
  min?: number;
  max?: number;
  step?: number;
  precision?: number;
  placeholder?: string;
  mono?: boolean;
  /** Takes effect after restart — adds an amber RESTART tag. */
  restart?: boolean;
  disabled?: boolean;
  reason?: string;
  /** Extra search terms. */
  keywords?: string[];
  /** path only: pick a folder (default) or a file. */
  pathKind?: "folder" | "file";
  /** path + pathKind "file": accepted extensions, e.g. ["png", "psd"]. */
  accept?: string[];
}

/** The file-system options a path setting's … key needs (FileDialog contract). */
export interface SettingFsOptions {
  fs?: (path: string[]) => FileListing;
  rootLabel?: string;
  places?: FilePlace[];
}

/** What SettingsPanel provides so a path setting's FileDialog opens over the whole panel. */
export interface SettingsHostValue {
  canBrowse: boolean;
  browse: (setting: Setting, value: string, onPick: (path: string) => void) => void;
}

// SettingsPanel provides { browse(setting, value, onPick) } so the FileDialog opens over the whole panel.
export const SettingsHost = createContext<SettingsHostValue | null>(null);

const hexHsv = (hex: unknown): Hsv | null => {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  const r = ((n >> 16) & 255) / 255;
  const g = ((n >> 8) & 255) / 255;
  const b = (n & 255) / 255;
  const mx = Math.max(r, g, b);
  const d = mx - Math.min(r, g, b);
  const h = d === 0 ? 0 : mx === r ? ((g - b) / d + 6) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: h * 60, s: mx ? d / mx : 0, v: mx };
};
const hsvHex = ({ h, s, v }: Hsv): string => {
  const f = (n: number) => {
    const k = (n + h / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255)
      .toString(16)
      .padStart(2, "0");
  };
  return `#${f(5)}${f(3)}${f(1)}`.toLowerCase();
};

// "~/.forge/backups" ⇄ [".forge", "backups"] under the dialog root.
export const pathSegs = (str: unknown): string[] =>
  String(str || "")
    .trim()
    .replace(/^~\/?|^\/+/, "")
    .split("/")
    .filter(Boolean);
export const segsPath = (segs: string[], rootLabel = "~"): string =>
  (rootLabel === "~" ? "~/" : "/") + segs.filter(Boolean).join("/");

/** The FileDialog options for browsing a path setting from its current value. */
export function browseOpts(s: Setting, value: unknown) {
  const segs = pathSegs(value);
  const kind = s.pathKind || "folder";
  return kind === "folder"
    ? { mode: "folder" as const, initialPath: segs, title: s.label }
    : {
        mode: "open" as const,
        initialPath: segs.slice(0, -1),
        defaultName: segs[segs.length - 1] || "",
        accept: s.accept,
        title: s.label,
      };
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const MOD: Record<string, string> = { Control: "Ctrl", Shift: "⇧", Alt: "Alt", Meta: "⌘" };

function KeyBind(props: { value?: string[]; onChange?: (v: string[]) => void }): JSX.Element {
  const [rec, setRec] = createSignal(false);
  createEffect(() => {
    if (!rec()) return;
    const k = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        setRec(false);
        return;
      }
      if (MOD[e.key]) return;
      const combo: string[] = [];
      if (e.ctrlKey) combo.push("Ctrl");
      if (e.altKey) combo.push("Alt");
      if (e.shiftKey) combo.push("⇧");
      if (e.metaKey) combo.push("⌘");
      combo.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
      props.onChange?.(combo);
      setRec(false);
    };
    window.addEventListener("keydown", k, true);
    onCleanup(() => window.removeEventListener("keydown", k, true));
  });
  const value = () => props.value ?? [];
  const mono = { fontFamily: "var(--font-mono)", fontSize: "10px" } as const;
  return (
    <span
      onClick={() => setRec(!rec())}
      tabIndex={0}
      role="button"
      onKeyDown={(e) => {
        if (!rec() && (e.key === "Enter" || e.key === " ")) {
          e.preventDefault();
          setRec(true);
        }
      }}
      style={sx({
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: "6px",
        height: "var(--h-panel-row)",
        padding: "0 4px 0 7px",
        boxSizing: "border-box",
        borderRadius: "var(--radius)",
        cursor: "pointer",
        outline: "none",
        background: rec() ? "var(--well-focus)" : "var(--well)",
        border: `1px solid ${rec() ? "var(--accent)" : "var(--well-border)"}`,
        boxShadow: rec() ? "var(--well-inset-row), 0 0 0 2px var(--accent-ring)" : "var(--well-inset-row)",
      })}
    >
      {rec() ? (
        <span style={sx({ ...mono, color: "var(--accent-tick)" })}>press keys · esc cancels</span>
      ) : value().length ? (
        <Keycap keys={value()} />
      ) : (
        <span style={sx({ ...mono, color: "var(--ink-disabled)" })}>unbound</span>
      )}
    </span>
  );
}

function PathControl(props: {
  s: Setting;
  value: string;
  onChange: (v: string) => void;
  fsOpts?: SettingFsOptions;
}): JSX.Element {
  const host = useContext(SettingsHost);
  const [open, setOpen] = createSignal(false);
  const fs = () => props.fsOpts?.fs;
  const can = () => !!host?.canBrowse || !!fs();
  const browse = () => (host?.canBrowse ? host.browse(props.s, props.value, props.onChange) : setOpen(true));
  return (
    <span style={sx({ display: "flex", gap: "4px", alignItems: "stretch" })}>
      <span style={sx({ flex: 1, minWidth: 0 })}>
        <TextField mono value={props.value} placeholder={props.s.placeholder} onChange={(v) => props.onChange(v)} />
      </span>
      <Key
        pad="0 7px"
        title={can() ? (props.s.pathKind === "file" ? "Choose file…" : "Choose folder…") : "No file system connected"}
        disabled={!can()}
        onClick={browse}
      >
        …
      </Key>
      <Show when={open() && fs()}>
        {(fsFn) => (
          <FileDialog
            {...untrack(() => browseOpts(props.s, props.value))}
            fs={fsFn()}
            rootLabel={props.fsOpts?.rootLabel}
            places={props.fsOpts?.places}
            onConfirm={(r) => {
              setOpen(false);
              props.onChange(segsPath([...r.path, r.name ?? ""], props.fsOpts?.rootLabel));
            }}
            onCancel={() => setOpen(false)}
          />
        )}
      </Show>
    </span>
  );
}

function ColorControl(props: { label?: string; value?: string; onChange?: (v: string) => void }): JSX.Element {
  const value = () => props.value ?? "#000000";
  const [open, setOpen] = createSignal(false);
  const [hsv, setHsv] = createSignal<Hsv | null>(null);
  const [ring, fp] = useFocusRing();
  let wrap: HTMLSpanElement | undefined;
  let sw: HTMLSpanElement | undefined;
  const [pop, setPop] = createSignal<HTMLSpanElement>();
  const show = () => {
    setHsv(hexHsv(value()) || { h: 0, s: 0, v: 0 });
    setOpen(true);
  };
  const close = (refocus: boolean) => {
    setOpen(false);
    if (refocus) sw?.focus();
  };
  createEffect(() => {
    if (!open()) return;
    const down = (e: MouseEvent) => {
      if (wrap && !wrap.contains(e.target as Node)) close(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        close(true);
      }
    };
    document.addEventListener("mousedown", down);
    window.addEventListener("keydown", key, true);
    onCleanup(() => {
      document.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key, true);
    });
  });
  // Reveal the sheet if it opened past the bottom of the scrolling page.
  createEffect(() => {
    const el = pop();
    if (!el) return;
    let sc = el.parentElement;
    while (sc && !/(auto|scroll)/.test(getComputedStyle(sc).overflowY)) sc = sc.parentElement;
    if (sc) {
      const over = el.getBoundingClientRect().bottom + 8 - sc.getBoundingClientRect().bottom;
      if (over > 0) sc.scrollTop += over;
    }
  });
  createEffect(
    on(value, (v) => {
      const cur = untrack(hsv);
      if (untrack(open) && cur && hexHsv(v) && hsvHex(cur) !== String(v).toLowerCase()) setHsv(hexHsv(v));
    }, { defer: true }),
  );
  return (
    <span ref={wrap} style={sx({ position: "relative", display: "flex", gap: "5px", alignItems: "center" })}>
      <span
        ref={sw}
        role="button"
        tabIndex={0}
        aria-label={`Pick ${props.label || "colour"}`}
        aria-expanded={open()}
        title="Pick colour"
        onFocus={fp.onFocus}
        onBlur={fp.onBlur}
        onClick={() => (open() ? close(false) : show())}
        onKeyDown={(e) => {
          if (isActivate(e)) {
            e.preventDefault();
            if (open()) close(true);
            else show();
          }
        }}
        style={sx({
          flex: "none",
          width: "22px",
          height: "var(--h-panel-row)",
          boxSizing: "border-box",
          borderRadius: "var(--radius)",
          cursor: "pointer",
          background: value(),
          border: `1px solid ${open() ? "var(--accent)" : "var(--edge-hard)"}`,
          boxShadow: `inset 0 1px 0 rgba(255,255,255,0.2)${open() ? ", 0 0 0 2px var(--accent-ring)" : ""}`,
          ...ringStyle(ring() && !open()),
        })}
      />
      <span style={sx({ flex: 1, minWidth: 0 })}>
        <TextField mono value={value()} onChange={(v) => props.onChange?.(v)} />
      </span>
      <Show when={open() && hsv()}>
        {(cur) => (
          <span ref={setPop} style={sx({ position: "absolute", top: "calc(100% + 7px)", left: "-95px", zIndex: "var(--z-sheet)" })}>
            <Popover title={props.label} onClose={() => close(true)}>
              <ColorPicker
                value={cur()}
                onChange={(x) => {
                  setHsv(x);
                  props.onChange?.(hsvHex(x));
                }}
              />
            </Popover>
          </span>
        )}
      </Show>
    </span>
  );
}

/**
 * The typed control for setting `s`. `value` is an accessor (see the header); `set` receives the
 * new value.
 */
export function renderControl(
  s: Setting,
  // biome-ignore lint/suspicious/noExplicitAny: a setting's value type follows its `type`.
  value: Accessor<any>,
  // biome-ignore lint/suspicious/noExplicitAny: as above.
  set: (v: any) => void,
  fsOpts?: SettingFsOptions,
): JSX.Element {
  switch (s.type) {
    case "toggle":
      return (
        <span style={sx({ display: "flex", justifyContent: "flex-end" })}>
          <Switch on={!!value()} onChange={set} />
        </span>
      );
    case "number":
      return (
        <NumberField
          value={value()}
          step={s.step ?? 1}
          min={s.min}
          max={s.max}
          precision={s.precision ?? 0}
          unit={s.unit}
          onChange={set}
        />
      );
    case "slider": {
      const lo = s.min ?? 0;
      const hi = s.max ?? 1;
      const p = s.precision ?? 2;
      return (
        <span style={sx({ display: "flex", alignItems: "center", gap: "8px" })}>
          <span style={sx({ flex: 1 })}>
            <Slider value={(value() - lo) / (hi - lo)} onChange={(v) => set(+(lo + v * (hi - lo)).toFixed(p))} />
          </span>
          <span
            style={sx({
              width: "40px",
              textAlign: "right",
              fontFamily: "var(--font-mono)",
              fontSize: "10px",
              color: "var(--ink-value)",
            })}
          >
            {Number(value()).toFixed(p)}
            {s.unit ? <span style={sx({ color: "var(--ink-dim)", marginLeft: "2px" })}>{s.unit}</span> : null}
          </span>
        </span>
      );
    }
    case "enum":
      return <Dropdown options={s.options ?? []} value={value()} onChange={set} />;
    case "choice":
      return (
        <SegmentedTabs
          tabs={(s.options ?? []).map((o) =>
            typeof o === "string" ? { id: o, label: o } : { id: o.value, label: o.label || o.value },
          )}
          value={value()}
          onChange={set}
        />
      );
    case "path":
      return <PathControl s={s} value={value()} onChange={set} fsOpts={fsOpts} />;
    case "color":
      return <ColorControl label={s.label} value={value()} onChange={set} />;
    case "keybind":
      return <KeyBind value={value()} onChange={set} />;
    default:
      return <TextField value={value()} mono={s.mono} placeholder={s.placeholder} onChange={set} />;
  }
}

/** One typed setting row: label + description left, typed control right, ↺ reset when changed from default. */
export interface SettingRowProps {
  setting: Setting;
  // biome-ignore lint/suspicious/noExplicitAny: a setting's value type follows its `type`.
  value?: any;
  // biome-ignore lint/suspicious/noExplicitAny: as above.
  onChange?: (key: string, value: any) => void;
  /** Search query to highlight in the label. */
  highlight?: string;
  controlWidth?: number;
  /** Filesystem for the path … key (FileDialog contract). Without it — and outside a SettingsPanel with fs — the key is disabled. */
  fs?: (path: string[]) => FileListing;
  /** "~" writes values as "~/a/b"; anything else as "/a/b". */
  rootLabel?: string;
  places?: FilePlace[];
}

export function SettingRow(rawProps: SettingRowProps): JSX.Element {
  const props = mergeProps({ controlWidth: 200, rootLabel: "~" }, rawProps);
  const v = () => (props.value === undefined ? props.setting.default : props.value);
  const changed = () => !same(v(), props.setting.default);
  const off = () => !!props.setting.disabled;
  const at = createMemo(() => {
    const h = props.highlight;
    return h ? props.setting.label.toLowerCase().indexOf(h.toLowerCase()) : -1;
  });
  const fsOpts: SettingFsOptions = {
    get fs() {
      return props.fs;
    },
    get rootLabel() {
      return props.rootLabel;
    },
    get places() {
      return props.places;
    },
  };
  // Built once per setting; the control reads the value through `v`.
  const control = createMemo(() => {
    const s = props.setting;
    return untrack(() => renderControl(s, v, (x) => props.onChange?.(s.key, x), fsOpts));
  });
  return (
    <div
      title={off() && props.setting.reason ? props.setting.reason : undefined}
      style={sx({
        display: "grid",
        gridTemplateColumns: `minmax(0, 1fr) ${props.controlWidth}px 18px`,
        gap: "12px",
        alignItems: "start",
        padding: "8px 0",
        boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.35)",
        opacity: off() ? 0.45 : 1,
        pointerEvents: off() ? "none" : undefined,
      })}
    >
      <div style={sx({ display: "flex", flexDirection: "column", gap: "3px", minWidth: 0, paddingTop: "3px" })}>
        <span
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "6px",
            fontSize: "11px",
            color: changed() ? "var(--ink-emph)" : "var(--ink-row)",
            textShadow: "var(--carve)",
          })}
        >
          {changed() ? (
            <span
              title="Changed from default"
              style={sx({
                flex: "none",
                width: "5px",
                height: "5px",
                borderRadius: "3px",
                background: "var(--accent-dirty)",
                boxShadow: "0 0 5px var(--accent-glow)",
                marginLeft: "-11px",
              })}
            />
          ) : null}
          <span style={sx({ minWidth: 0 })}>
            <Show when={at() >= 0} fallback={props.setting.label}>
              {props.setting.label.slice(0, at())}
              <span style={sx({ color: "var(--accent-match)" })}>
                {props.setting.label.slice(at(), at() + (props.highlight ?? "").length)}
              </span>
              {props.setting.label.slice(at() + (props.highlight ?? "").length)}
            </Show>
          </span>
          {props.setting.restart ? (
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "8.5px",
                letterSpacing: "0.1em",
                textTransform: "uppercase",
                color: "var(--warn-meta)",
              })}
            >
              restart
            </span>
          ) : null}
        </span>
        {props.setting.description ? (
          <span style={sx({ fontSize: "10.5px", lineHeight: 1.45, color: "var(--ink-muted)", textWrap: "pretty" })}>
            {props.setting.description}
          </span>
        ) : null}
      </div>
      <div style={sx({ minWidth: 0 })}>{control()}</div>
      <span style={sx({ paddingTop: "2px", visibility: changed() ? "visible" : "hidden" })}>
        <Key
          tone="ghost"
          size={17}
          pad="0"
          fontSize={10}
          title={`Reset to ${Array.isArray(props.setting.default) ? props.setting.default.join(" ") : String(props.setting.default)}`}
          onClick={() => props.onChange?.(props.setting.key, props.setting.default)}
        >
          ↺
        </Key>
      </span>
    </div>
  );
}
