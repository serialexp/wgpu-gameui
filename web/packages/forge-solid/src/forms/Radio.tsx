// Port of components/forms/Radio.jsx (Forge DS snapshot 1797569150-6948).
//
// 13px true circle. Off = socket (well fill, inner shadow, lit rim — see --socket-* tokens).
// On = raised accent disc with a 1px plinth drop + dark pip. Not built on Key: a padding
// plinth under a circle clamps to a capsule and reads as an egg.

import { createSignal, For, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { ringStyle, useFocusRing } from "../layout/focus.ts";

export interface RadioOption {
  value: string;
  label: JSX.Element;
}

/** Round 13px keys; one latched accent. */
export interface RadioProps {
  options: RadioOption[];
  value?: string;
  onChange?: (v: string) => void;
  direction?: "column" | "row";
}

function Dot(props: { on: boolean; hover: boolean; ring: boolean }): JSX.Element {
  const style = (): SxStyle => {
    const k = props.hover ? "-hover" : "";
    return props.on
      ? {
          background: `linear-gradient(180deg, var(--accent-key${k}-top), var(--accent-key${k}-bottom))`,
          border: "1px solid rgba(0,0,0,0.5)",
          boxShadow: "var(--accent-key-inset), 0 1px 0 var(--plinth)",
        }
      : {
          background: props.hover ? "var(--socket-fill-hover)" : "var(--socket-fill)",
          border: "1px solid var(--socket-border)",
          boxShadow: `var(--socket-inset), ${props.hover ? "var(--socket-rim-hover)" : "var(--socket-rim)"}`,
        };
  };
  return (
    <span
      style={sx(
        {
          flex: "none",
          width: "13px",
          height: "13px",
          borderRadius: "50%",
          boxSizing: "border-box",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        },
        style(),
        ringStyle(props.ring),
      )}
    >
      <Show when={props.on}>
        <span
          style={sx({
            width: "5px",
            height: "5px",
            borderRadius: "50%",
            background: "var(--ink-on-accent-key)",
            boxShadow: "0 1px 0 rgba(255,255,255,0.25)",
          })}
        />
      </Show>
    </span>
  );
}

// One Tab stop for the group (the selected option); arrows move and select, wrapping.
export function Radio(rawProps: RadioProps): JSX.Element {
  const props = mergeProps({ options: [] as RadioOption[], direction: "column" as const }, rawProps);
  const [hov, setHov] = createSignal<string | null>(null);
  const [ring, fp] = useFocusRing();
  const [fv, setFv] = createSignal<string | null>(null);
  const refs: Record<string, HTMLElement> = {};
  const stop = () => (props.options.some((o) => o.value === props.value) ? props.value : props.options[0]?.value);
  const key = (e: KeyboardEvent, i: number) => {
    const opts = props.options;
    const d =
      e.key === "ArrowDown" || e.key === "ArrowRight" ? 1 : e.key === "ArrowUp" || e.key === "ArrowLeft" ? -1 : 0;
    if (e.key === " ") {
      e.preventDefault();
      props.onChange?.(opts[i].value);
      return;
    }
    if (!d) return;
    e.preventDefault();
    const n = opts[(i + d + opts.length) % opts.length];
    props.onChange?.(n.value);
    refs[n.value]?.focus();
  };
  return (
    <div
      role="radiogroup"
      style={sx({
        display: "flex",
        flexDirection: props.direction,
        gap: props.direction === "column" ? "max(0px, calc(var(--gap-section) - var(--hit-min)))" : "14px",
      })}
    >
      <For each={props.options}>
        {(o, i) => {
          const on = () => o.value === props.value;
          return (
            <span
              ref={(el) => {
                refs[o.value] = el;
              }}
              tabIndex={o.value === stop() ? 0 : -1}
              role="radio"
              aria-checked={on()}
              onFocus={(e) => {
                fp.onFocus(e);
                setFv(o.value);
              }}
              onBlur={fp.onBlur}
              onKeyDown={(e) => key(e, i())}
              onClick={() => props.onChange?.(o.value)}
              onMouseEnter={() => setHov(o.value)}
              onMouseLeave={() => setHov(null)}
              style={sx({
                display: "inline-flex",
                alignItems: "center",
                gap: "8px",
                minHeight: "var(--hit-min)",
                minWidth: "var(--hit-min)",
                cursor: "pointer",
                userSelect: "none",
                outline: "none",
              })}
            >
              <Dot on={on()} hover={hov() === o.value} ring={ring() && fv() === o.value} />
              <span style={sx({ fontSize: "var(--text-body)", color: on() ? "var(--ink-menu)" : "var(--ink-chip)" })}>
                {o.label}
              </span>
            </span>
          );
        }}
      </For>
    </div>
  );
}
