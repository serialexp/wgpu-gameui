// Stopping an event at a surface (a Modal's sheet, a menu, a drop-up, a window's title keys) the
// way upstream's React `stopPropagation` does. See README, "Stopping an event at a surface".
//
// Call it from a *delegated* handler (`onMouseDown`, `onKeyDown`), never a native `on:` one. Solid
// runs delegated handlers at the document, innermost first, so every control inside the surface
// (a Key's press, a Slider's drag, an input's Escape) has already had the event. Stopping here ends
// Solid's walk before any outer delegated handler (a Modal's backdrop, a title bar's drag), and keeps
// the event from window listeners (the outside-press closers) and from document listeners added after
// Solid's own, as React's root listener keeps it from both. A native stop would instead run before
// every delegated handler inside the surface and swallow them.

/** End a delegated event at this surface, as React's `stopPropagation` would. */
export function stopAtSurface(e: Event): void {
  e.stopImmediatePropagation();
}
