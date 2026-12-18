// Port of components/forms/Switch.jsx (Forge DS snapshot 1797569150-6948).
//
// Addition to upstream (docs/design/forge-web.md, Phase 4): `mark` draws the switch alone, for a row
// that is itself the switch (ListRow with `checked`): no role, no focus, hidden from assistive tech.

import { type JSX, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { isActivate, ringStyle, useFocusRing } from "../layout/focus.ts";

/** 28×15 pill switch for inline booleans in popovers. */
export interface SwitchProps {
  on?: boolean;
  onChange?: (on: boolean) => void;
  /** Draw only the switch, for a control that is something else (a ListRow with `checked`): no role, not focusable, aria-hidden, no tap padding. */
  mark?: boolean;
}

/** The track and its knob. */
function Track(props: { on?: boolean; ring: boolean }): JSX.Element {
  return (
    <span
      style={sx(
        {
          display: "inline-flex",
          alignItems: "center",
          width: "var(--switch-w)",
          height: "var(--switch-h)",
          padding: "1px",
          boxSizing: "border-box",
          borderRadius: "calc(var(--switch-h) / 2)",
          cursor: "pointer",
          justifyContent: props.on ? "flex-end" : "flex-start",
          background: props.on ? "var(--accent-switch)" : "rgba(0,0,0,0.5)",
          border: "1px solid var(--edge-hard)",
          boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)",
        },
        ringStyle(props.ring),
      )}
    >
      <span
        style={sx({
          display: "block",
          width: "calc(var(--switch-h) - 4px)",
          height: "calc(var(--switch-h) - 4px)",
          borderRadius: "50%",
          background: "linear-gradient(180deg, #ffffff, #c6ced5)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.9), 0 1px 2px rgba(0,0,0,0.6)",
        })}
      />
    </span>
  );
}

export function Switch(props: SwitchProps): JSX.Element {
  return (
    <Show when={!props.mark} fallback={<SwitchMark on={props.on} />}>
      <SwitchControl {...props} />
    </Show>
  );
}

function SwitchMark(props: { on?: boolean }): JSX.Element {
  return (
    <span aria-hidden="true" data-switch-mark="" style={sx({ display: "inline-flex", flex: "none" })}>
      <Track on={props.on} ring={false} />
    </span>
  );
}

function SwitchControl(props: SwitchProps): JSX.Element {
  const [ring, fp] = useFocusRing();
  const flip = () => props.onChange?.(!props.on);
  // Outer span pads the tap area to --hit-min; the track is drawn at --switch-w × --switch-h.
  return (
    <span
      onClick={flip}
      tabIndex={0}
      role="switch"
      aria-checked={!!props.on}
      onFocus={fp.onFocus}
      onBlur={fp.onBlur}
      onKeyDown={(e) => {
        if (isActivate(e)) {
          e.preventDefault();
          flip();
        }
      }}
      style={sx({
        display: "inline-flex",
        alignItems: "center",
        justifyContent: "center",
        minHeight: "var(--hit-min)",
        minWidth: "var(--hit-min)",
        outline: "none",
        cursor: "pointer",
      })}
    >
      <Track on={props.on} ring={ring()} />
    </span>
  );
}
