// Port of components/layout/Modal.jsx (Forge DS snapshot 1797569150-6948).
//
// Sheet over a blurred, dimmed backdrop. Footer keys are passed as children of `actions`.
// Keyboard: focus moves in on open (first [data-autofocus] focusable, else the first focusable),
// Tab/Shift+Tab cycle inside, Esc calls onClose, and focus returns to the opener on unmount.

import { createUniqueId, type JSX, mergeProps, onCleanup, onMount } from "solid-js";
import { sx } from "../foundation/sx.ts";
import type { StatusTone } from "../feedback/StatusIcon.tsx";
import { stopAtSurface } from "../foundation/surface.ts";
import { Sheet } from "./Sheet.tsx";

const FOCUSABLE = '[tabindex="0"], input:not([disabled]), textarea:not([disabled]), select:not([disabled])';

/** Sheet over a dimmed, blurred backdrop. Traps Tab, Esc closes, focus returns on close. */
export interface ModalProps {
  title: JSX.Element;
  children?: JSX.Element;
  /** Footer keys, right-aligned. Order: secondary … primary last. Mark the default key's wrapper with data-autofocus. */
  actions?: JSX.Element;
  width?: number;
  /** Absolute within the nearest positioned parent (previews). */
  inline?: boolean;
  /** Esc (and backdrop, if dismissOnBackdrop). */
  onClose?: () => void;
  /** StatusIcon beside the title. */
  tone?: StatusTone;
  /** Custom mark instead of the tone glyph (e.g. a Thumb). */
  icon?: JSX.Element;
  /** "alertdialog" for interruptions that need a decision. Default "dialog". */
  role?: "dialog" | "alertdialog";
  /** Move focus in on mount and restore it on unmount. Read once. Default true. */
  autoFocus?: boolean;
  /** Clicking the backdrop calls onClose. Default false — dialogs that ask something shouldn't vanish on a stray click. */
  dismissOnBackdrop?: boolean;
}

export function Modal(rawProps: ModalProps): JSX.Element {
  const props = mergeProps(
    { width: 300, inline: false, role: "dialog" as const, autoFocus: true, dismissOnBackdrop: false },
    rawProps,
  );
  let card: HTMLDivElement | undefined;
  const id = createUniqueId();
  onMount(() => {
    const auto = props.autoFocus;
    const prev = document.activeElement as HTMLElement | null;
    if (auto && card) {
      const pref = card.querySelector("[data-autofocus]");
      const el = (pref ? (pref.matches(FOCUSABLE) ? pref : pref.querySelector(FOCUSABLE)) : card.querySelector(FOCUSABLE)) as
        | HTMLElement
        | null;
      (el || card).focus();
      if (el && "select" in el && el.hasAttribute("data-select")) (el as HTMLInputElement).select();
    }
    onCleanup(() => {
      if (auto && prev?.focus && document.contains(prev)) prev.focus();
    });
  });
  const key = (e: KeyboardEvent) => {
    if (e.key === "Escape" && props.onClose) {
      stopAtSurface(e);
      e.preventDefault();
      props.onClose();
      return;
    }
    if (e.key !== "Tab" || !card) return;
    const els = Array.from(card.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
      (el) => el.offsetParent !== null && el.getAttribute("aria-disabled") !== "true",
    );
    if (!els.length) {
      e.preventDefault();
      return;
    }
    const i = els.indexOf(document.activeElement as HTMLElement);
    if (e.shiftKey && i <= 0) {
      e.preventDefault();
      els[els.length - 1].focus();
    } else if (!e.shiftKey && i === els.length - 1) {
      e.preventDefault();
      els[0].focus();
    }
  };
  return (
    <div
      onMouseDown={() => {
        if (props.dismissOnBackdrop) props.onClose?.();
      }}
      style={sx({
        position: props.inline ? "absolute" : "fixed",
        inset: 0,
        zIndex: "var(--z-sheet)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        background: "rgba(4,6,8,0.45)",
        backdropFilter: "blur(3px)",
        padding: "12px",
      })}
    >
      <Sheet
        title={props.title}
        description={props.children}
        actions={props.actions}
        width={props.width}
        tone={props.tone}
        icon={props.icon}
        surfaceRef={(el) => {
          card = el;
        }}
        role={props.role}
        labelId={id}
        onKeyDown={key}
        onMouseDown={stopAtSurface}
        surfaceProps={{ "aria-modal": "true" }}
      />
    </div>
  );
}
