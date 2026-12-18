// Port of components/layout/SpanTabs.jsx (Forge DS snapshot 1797569150-6948).
//
// Full-width tab strip: tabs share the bar equally (flex 1 1 0) and ellipsize. The active tab
// stands up out of the bar (raised, lit top edge, drops 2px to meet the content); the rest sit
// recessed. Roving tabindex: ←/→ move and select (skipping disabled), Home/End jump.

import { createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { isActivate, ringStyle } from "./focus.ts";

export interface SpanTab {
  id: string;
  label: string;
  glyph?: string;
  count?: number | string;
  dirty?: boolean;
  disabled?: boolean;
  reason?: string;
}

/** Full-width tab strip: tabs split the bar equally, active tab raised, others recessed. ←/→ Home/End. */
export interface SpanTabsProps {
  /** `count` = mono meta after the label. `dirty` = accent dot on inactive tabs. `disabled` dims and is skipped by arrows; `reason` is its tooltip. */
  tabs: SpanTab[];
  /** Controlled selection. Omit for uncontrolled (starts on the first tab). */
  value?: string;
  onChange?: (id: string) => void;
  /** Bar height in px. Default 27. */
  height?: number;
  /** Space between tabs. Default var(--tab-gap) = 2px. */
  gap?: number | string;
  /** Left/right inset of the strip. Default var(--tab-strip-pad) = 4px. */
  inset?: number | string;
  /** Space left/right of each label, inside the tab. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

const px = (v: number | string) => (typeof v === "number" ? `${v}px` : v);

export function SpanTabs(rawProps: SpanTabsProps): JSX.Element {
  const props = mergeProps({ tabs: [] as SpanTab[], height: 27 }, rawProps);
  const [local, setLocal] = createSignal<string | null>(null);
  const [ring, setRing] = createSignal<string | null>(null);
  const refs: Record<string, HTMLElement> = {};
  const cur = () => (props.value != null ? props.value : (local() ?? props.tabs[0]?.id));
  const pick = (id: string) => {
    setLocal(id);
    props.onChange?.(id);
  };
  const key = (e: KeyboardEvent, i: number) => {
    const tabs = props.tabs;
    const on = tabs.map((_, j) => j).filter((j) => !tabs[j].disabled);
    if (!on.length) return;
    let n: number | undefined;
    if (e.key === "ArrowRight") n = on.find((j) => j > i) ?? on[0];
    if (e.key === "ArrowLeft") n = [...on].reverse().find((j) => j < i) ?? on[on.length - 1];
    if (e.key === "Home") n = on[0];
    if (e.key === "End") n = on[on.length - 1];
    if (n != null) {
      e.preventDefault();
      pick(tabs[n].id);
      refs[tabs[n].id]?.focus();
      return;
    }
    if (isActivate(e) && !tabs[i].disabled) {
      e.preventDefault();
      pick(tabs[i].id);
    }
  };
  return (
    <div
      role="tablist"
      style={sx(
        {
          display: "flex",
          alignItems: "stretch",
          gap: props.gap != null ? px(props.gap) : "var(--tab-gap)",
          height: `${props.height}px`,
          padding: `0 ${props.inset != null ? px(props.inset) : "var(--tab-strip-pad)"}`,
          boxSizing: "border-box",
          background: "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.012))",
          borderBottom: "1px solid var(--rule)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)",
          fontFamily: "var(--font-sans)",
        },
        props.style,
      )}
    >
      <For each={props.tabs}>
        {(t, i) => {
          const [h, setH] = createSignal(false);
          const a = () => t.id === cur();
          const off = !!t.disabled;
          return (
            <span
              ref={(el) => {
                refs[t.id] = el;
              }}
              role="tab"
              aria-selected={a()}
              aria-disabled={off || undefined}
              tabIndex={a() ? 0 : -1}
              title={off && t.reason ? t.reason : undefined}
              onClick={() => {
                if (!off) pick(t.id);
              }}
              onKeyDown={(e) => key(e, i())}
              onFocus={(e) => {
                let v = true;
                try {
                  v = e.currentTarget.matches(":focus-visible");
                } catch {
                  // A browser without :focus-visible shows the ring, as upstream does.
                }
                setRing(v ? t.id : null);
              }}
              onBlur={() => setRing(null)}
              onMouseEnter={() => setH(true)}
              onMouseLeave={() => setH(false)}
              style={sx(
                {
                  flex: "1 1 0",
                  minWidth: 0,
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  gap: "6px",
                  padding: `0 ${props.tabPadding != null ? px(props.tabPadding) : "var(--tab-pad-x)"}`,
                  marginTop: a() ? "2px" : 0,
                  marginBottom: a() ? 0 : "2px",
                  border: `1px solid ${a() ? "rgba(0,0,0,0.55)" : "rgba(0,0,0,0.35)"}`,
                  borderBottom: "none",
                  borderTopLeftRadius: "var(--radius)",
                  borderTopRightRadius: "var(--radius)",
                  background: a()
                    ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.045))"
                    : h() && !off
                      ? "rgba(255,255,255,0.07)"
                      : "rgba(0,0,0,0.22)",
                  boxShadow: a() ? "inset 0 1px 0 rgba(255,255,255,0.24)" : "inset 0 2px 3px rgba(0,0,0,0.3)",
                  cursor: off ? "default" : "pointer",
                  userSelect: "none",
                  opacity: off ? 0.45 : 1,
                },
                ringStyle(ring() === t.id, "inset"),
              )}
            >
              <Show when={t.glyph}>
                <span
                  style={sx({
                    fontSize: "10px",
                    color: off ? "var(--ink-disabled-glyph)" : a() ? "var(--ink-icon)" : "var(--ink-caption)",
                  })}
                >
                  {renderGlyph(t.glyph)}
                </span>
              </Show>
              <span
                style={sx({
                  fontSize: "var(--text-menu)",
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  color: off ? "var(--ink-disabled)" : a() ? "var(--ink-max)" : "var(--ink-tab)",
                  textShadow: "var(--carve)",
                })}
              >
                {t.label}
              </span>
              <Show when={t.count != null && t.count !== ""}>
                <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-caption)" })}>
                  {t.count}
                </span>
              </Show>
              <Show when={t.dirty && !a()}>
                <span
                  style={sx({
                    width: "5px",
                    height: "5px",
                    flex: "none",
                    borderRadius: "3px",
                    background: "var(--accent-dirty)",
                    boxShadow: "0 0 5px var(--accent-glow)",
                  })}
                />
              </Show>
            </span>
          );
        }}
      </For>
    </div>
  );
}
