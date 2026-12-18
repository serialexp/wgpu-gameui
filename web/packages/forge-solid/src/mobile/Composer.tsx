// Port of components/mobile/Composer.jsx (Forge DS snapshot 1797569150-6948).
//
// Touch message composer, docked to the bottom edge (TabBar is hidden on a pushed conversation).
// Send is the accent key in the well's row; while a turn runs, Stop takes the slot and Send appears
// beside it only when there's text. The status line under it carries run / connection state and a
// tappable context meter — Compact lives behind the meter, not as a key. Offline (no server
// connection) disables Send and says so; being connected is the norm and shows nothing.

import { createEffect, type JSX, Match, mergeProps, on, Show, Switch } from "solid-js";
import { StatusDot } from "../feedback/StatusDot.tsx";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { keepControlled } from "../forms/wellStyle.ts";
import { renderGlyph } from "../keys/Icon.tsx";
import { Key } from "../keys/Key.tsx";

/** Token count as the meter shows it: 950, 12k, 1.2M. */
export const fmtTokens = (n: number): string =>
  n >= 1e6 ? `${(n / 1e6).toFixed(1)}M` : n >= 1e3 ? `${Math.round(n / 1e3)}k` : String(n);

const BIG: SxStyle = { height: "44px", width: "44px", padding: 0, justifyContent: "center" };
/** The well's text: 22px lines between 11px pads, one line (a 44pt well) to six. */
const LINE = 22;
const PAD_Y = 22;
const MAX_TEXT = 6 * LINE;

/** Touch message composer (a.k.a. chat input, prompt bar) docked to the bottom edge. Auto-growing well (≤ 6 lines) + 44pt Send / Stop keys + status line with run / offline state and a tappable context meter. */
export interface ComposerProps {
  value?: string;
  onChange?: (v: string) => void;
  /** Send key or ⌘/Ctrl+Enter. */
  onSend?: (v: string) => void;
  /** Shown as the danger key while `running`. */
  onStop?: () => void;
  running?: boolean;
  /** No connection to the server: Send disabled, "Offline — reconnecting" on the status line. Connected shows nothing. */
  offline?: boolean;
  /** Token use. Meter turns warn at 80%. */
  context?: { used: number; max: number };
  /** Tap on the meter — open the session sheet at Context (Compact / Clear). */
  onContext?: () => void;
  placeholder?: string;
  /** Home-indicator inset in pt. */
  safeBottom?: number;
  disabled?: boolean;
}

export function Composer(rawProps: ComposerProps): JSX.Element {
  const props = mergeProps(
    { value: "", running: false, offline: false, placeholder: "Send a message…", safeBottom: 0, disabled: false },
    rawProps,
  );
  let ta: HTMLTextAreaElement | undefined;
  // Grow with the text, up to six 22px lines.
  // Deviation: upstream sets `height` to `scrollHeight`, which counts the 11px pads, on a
  // content-box textarea, so one line drew 66px (not the 44pt well) and its 132px cap held five
  // lines plus a blank one. The content height is `scrollHeight` less the pads.
  createEffect(
    on(
      () => props.value,
      () => {
        if (!ta) return;
        ta.style.height = "0px";
        ta.style.height = `${Math.min(Math.max(ta.scrollHeight - PAD_Y, LINE), MAX_TEXT)}px`;
      },
    ),
  );
  const has = () => props.value.trim().length > 0;
  const send = () => {
    if (has() && props.onSend && !props.disabled && !props.offline) props.onSend(props.value);
  };
  const pct = () => (props.context ? Math.min(1, props.context.used / props.context.max) : 0);
  const hot = () => pct() >= 0.8;
  return (
    <div
      style={sx({
        flex: "none",
        display: "flex",
        flexDirection: "column",
        gap: "6px",
        padding: `10px 12px ${6 + props.safeBottom}px`,
        background: "var(--surface-status-opaque)",
        borderTop: "1px solid #040506",
        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05), var(--cast-up)",
        position: "relative",
        zIndex: 2,
      })}
    >
      <div style={sx({ display: "flex", alignItems: "flex-end", gap: "8px" })}>
        <div
          style={sx({
            flex: 1,
            minWidth: 0,
            minHeight: "44px",
            display: "flex",
            alignItems: "center",
            padding: "0 12px",
            boxSizing: "border-box",
            background: "var(--surface-well, #07090b)",
            border: "1px solid rgba(0,0,0,0.85)",
            borderRadius: "var(--radius)",
            boxShadow: "inset 0 1px 2px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.05)",
          })}
        >
          <textarea
            ref={ta}
            rows={1}
            value={props.value}
            disabled={props.disabled}
            placeholder={props.placeholder}
            onInput={(e) => {
              props.onChange?.(e.currentTarget.value);
              keepControlled(e.currentTarget, props.value);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
                e.preventDefault();
                send();
              }
            }}
            style={sx({
              flex: 1,
              minWidth: 0,
              resize: "none",
              background: "none",
              border: "none",
              outline: "none",
              padding: "11px 0",
              margin: 0,
              color: "var(--ink-value)",
              fontSize: "16px",
              lineHeight: "22px",
              fontFamily: "var(--font-sans)",
            })}
          />
        </div>
        <Show when={props.running}>
          <Key tone="danger" title="Stop turn" onClick={props.onStop && (() => props.onStop?.())} faceStyle={BIG}>
            {renderGlyph("stop:fill", "18px")}
          </Key>
        </Show>
        <Show when={!props.running || has()}>
          <Key
            tone="accent"
            title={props.offline ? "Offline — can't send" : "Send"}
            disabled={!has() || props.disabled || props.offline}
            onClick={send}
            faceStyle={BIG}
          >
            {renderGlyph("arrow-up:bold", "20px")}
          </Key>
        </Show>
      </div>
      <div
        style={sx({
          height: "24px",
          display: "flex",
          alignItems: "center",
          gap: "8px",
          fontFamily: "var(--font-mono)",
          fontSize: "11px",
          color: "var(--ink-caption)",
        })}
      >
        <Switch>
          <Match when={props.offline}>
            <StatusDot tone="error" size={7} title="No connection to the server" />
            <span style={{ color: "var(--ink-row)" }}>Offline — reconnecting</span>
          </Match>
          <Match when={props.running}>
            <StatusDot tone="running" size={7} />
            <span style={{ color: "var(--ink-row)" }}>Running</span>
          </Match>
        </Switch>
        <Show when={props.context}>
          {(ctx) => (
            <span
              role="button"
              tabIndex={0}
              onClick={() => props.onContext?.()}
              onKeyDown={(e) => {
                if ((e.key === "Enter" || e.key === " ") && props.onContext) {
                  e.preventDefault();
                  props.onContext();
                }
              }}
              title="Context — tap to compact"
              style={sx({
                marginLeft: "auto",
                height: "24px",
                display: "flex",
                alignItems: "center",
                gap: "8px",
                padding: "0 2px 0 10px",
                cursor: props.onContext ? "pointer" : "default",
                outline: "none",
                WebkitTapHighlightColor: "transparent",
              })}
            >
              <span
                style={sx({
                  width: "64px",
                  height: "5px",
                  borderRadius: "1px",
                  background: "rgba(0,0,0,0.6)",
                  boxShadow: "inset 0 1px 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.05)",
                  overflow: "hidden",
                  display: "flex",
                })}
              >
                <span
                  data-context-fill=""
                  style={sx({
                    width: `${pct() * 100}%`,
                    background: hot() ? "oklch(0.75 0.14 var(--hue-warn, 75))" : "var(--ink-icon)",
                  })}
                />
              </span>
              <span style={sx({ color: hot() ? "oklch(0.8 0.13 var(--hue-warn, 75))" : "var(--ink-row)" })}>
                {fmtTokens(ctx().used)}
              </span>
              <span>/ {fmtTokens(ctx().max)}</span>
            </span>
          )}
        </Show>
      </div>
    </div>
  );
}
