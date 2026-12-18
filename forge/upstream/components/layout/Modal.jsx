import React from "react";
import { Sheet } from "./Sheet.jsx";

const FOCUSABLE = '[tabindex="0"], input:not([disabled]), textarea:not([disabled]), select:not([disabled])';

// Sheet over a blurred, dimmed backdrop. Footer keys are passed as children of `actions`.
// Keyboard: focus moves in on open (first [data-autofocus] focusable, else the first focusable),
// Tab/Shift+Tab cycle inside, Esc calls onClose, and focus returns to the opener on unmount.
export function Modal({ title, children, actions, width = 300, inline = false, onClose, tone, icon, role = "dialog", autoFocus = true, dismissOnBackdrop = false }) {
  const card = React.useRef(null);
  const id = React.useRef("fm-" + Math.random().toString(36).slice(2, 8)).current;
  React.useEffect(() => {
    const prev = document.activeElement;
    if (autoFocus && card.current) {
      const pref = card.current.querySelector("[data-autofocus]");
      const el = pref ? (pref.matches(FOCUSABLE) ? pref : pref.querySelector(FOCUSABLE)) : card.current.querySelector(FOCUSABLE);
      (el || card.current).focus();
      if (el && el.select && el.hasAttribute("data-select")) el.select();
    }
    return () => { if (autoFocus && prev && prev.focus && document.contains(prev)) prev.focus(); };
  }, []);
  const key = e => {
    if (e.key === "Escape" && onClose) { e.stopPropagation(); e.preventDefault(); onClose(); return; }
    if (e.key !== "Tab") return;
    const els = Array.from(card.current.querySelectorAll(FOCUSABLE)).filter(el => el.offsetParent !== null && el.getAttribute("aria-disabled") !== "true");
    if (!els.length) { e.preventDefault(); return; }
    const i = els.indexOf(document.activeElement);
    if (e.shiftKey && i <= 0) { e.preventDefault(); els[els.length - 1].focus(); }
    else if (!e.shiftKey && i === els.length - 1) { e.preventDefault(); els[0].focus(); }
  };
  return (
    <div onMouseDown={() => dismissOnBackdrop && onClose && onClose()} style={{ position: inline ? "absolute" : "fixed", inset: 0, zIndex: "var(--z-sheet)", display: "flex", alignItems: "center", justifyContent: "center",
      background: "rgba(4,6,8,0.45)", backdropFilter: "blur(3px)", padding: "12px" }}>
      <Sheet title={title} description={children} actions={actions} width={width} tone={tone} icon={icon}
        surfaceRef={card} role={role} labelId={id} onKeyDown={key} onMouseDown={e => e.stopPropagation()} surfaceProps={{ "aria-modal": "true" }} />
    </div>
  );
}
