// Port of components/layout/DocumentTabs.jsx (Forge DS snapshot 1797569150-6948).
//
// Active tab is a face plate lifted flush with the content below; inactive tabs sit recessed.
// The dirty dot becomes the close key on hover.

import { createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";
import { isActivate, ringStyle, useFocusRing } from "./focus.ts";

export interface DocumentTab {
  id: string;
  label: string;
  dirty?: boolean;
}

/** 27px document tab strip; active tab lifts flush with content. */
export interface DocumentTabsProps {
  docs: DocumentTab[];
  value?: string;
  onChange?: (id: string) => void;
  onClose?: (id: string) => void;
  children?: JSX.Element;
  /** Space between tabs. Default var(--tab-gap) = 2px. */
  gap?: number | string;
  /** Left/right inset of the strip. Default var(--tab-strip-pad) = 4px. */
  inset?: number | string;
  /** Space left/right of each label, inside the tab. Default var(--tab-pad-x) = 10px. */
  tabPadding?: number | string;
}

const px = (v: number | string) => (typeof v === "number" ? `${v}px` : v);

export function DocumentTabs(rawProps: DocumentTabsProps): JSX.Element {
  const props = mergeProps({ docs: [] as DocumentTab[] }, rawProps);
  const [hov, setHov] = createSignal<string | null>(null);
  const [ring, fp] = useFocusRing();
  const [fid, setFid] = createSignal<string | null>(null);
  return (
    <div
      style={sx({
        borderRadius: "var(--radius)",
        border: "1px solid var(--edge-hard)",
        overflow: "hidden",
        background: "rgba(0,0,0,0.3)",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "stretch",
          height: "var(--h-doc-tab)",
          gap: props.gap != null ? px(props.gap) : "var(--tab-gap)",
          padding: `0 ${props.inset != null ? px(props.inset) : "var(--tab-strip-pad)"}`,
          background: "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.012))",
          borderBottom: "1px solid var(--rule)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.1)",
        })}
      >
        <For each={props.docs}>
          {(d) => {
            const a = () => props.value === d.id;
            const h = () => hov() === d.id;
            return (
              <span
                tabIndex={0}
                role="tab"
                aria-selected={a()}
                onFocus={(e) => {
                  fp.onFocus(e);
                  setFid(d.id);
                }}
                onBlur={fp.onBlur}
                onKeyDown={(e) => {
                  if (isActivate(e)) {
                    e.preventDefault();
                    props.onChange?.(d.id);
                  }
                }}
                onClick={() => props.onChange?.(d.id)}
                onMouseEnter={() => setHov(d.id)}
                onMouseLeave={() => setHov(null)}
                style={sx(
                  {
                    display: "flex",
                    alignItems: "center",
                    gap: "6px",
                    padding: `0 ${props.tabPadding != null ? px(props.tabPadding) : "var(--tab-pad-x)"}`,
                    marginTop: a() ? "2px" : 0,
                    marginBottom: a() ? 0 : "2px",
                    borderTopLeftRadius: "var(--radius)",
                    borderTopRightRadius: "var(--radius)",
                    cursor: "pointer",
                    userSelect: "none",
                    background: a()
                      ? "linear-gradient(180deg, rgba(255,255,255,0.13), rgba(255,255,255,0.045))"
                      : h()
                        ? "rgba(255,255,255,0.07)"
                        : "rgba(0,0,0,0.22)",
                    border: `1px solid rgba(0,0,0,${a() ? 0.55 : 0.35})`,
                    borderBottom: "none",
                    boxShadow: a() ? "inset 0 1px 0 rgba(255,255,255,0.24)" : "inset 0 2px 3px rgba(0,0,0,0.3)",
                  },
                  ringStyle(ring() && fid() === d.id, "inset"),
                )}
              >
                <span
                  style={sx({
                    fontSize: "var(--text-menu)",
                    whiteSpace: "nowrap",
                    color: a() ? "var(--ink-max)" : h() ? "var(--ink-title)" : "var(--ink-tab)",
                    textShadow: "var(--carve)",
                  })}
                >
                  {d.label}
                </span>
                <Show
                  when={h() || !d.dirty}
                  fallback={
                    <span
                      style={sx({
                        width: "5px",
                        height: "5px",
                        margin: "0 3.5px",
                        borderRadius: "3px",
                        background: "var(--accent-dirty)",
                        boxShadow: "0 0 5px oklch(0.74 0.11 var(--hue-accent) / 0.5)",
                      })}
                    />
                  }
                >
                  <span
                    on:click={(e) => {
                      e.stopPropagation();
                      props.onClose?.(d.id);
                    }}
                    style={sx({
                      width: "12px",
                      textAlign: "center",
                      fontSize: "11px",
                      color: h() ? "var(--ink-cell)" : "transparent",
                    })}
                  >
                    ×
                  </span>
                </Show>
              </span>
            );
          }}
        </For>
        <span style={sx({ marginLeft: "auto", display: "flex", alignItems: "center" })}>
          <Key tone="ghost" size={17} pad="0">
            ⋯
          </Key>
        </span>
      </div>
      {props.children}
    </div>
  );
}
