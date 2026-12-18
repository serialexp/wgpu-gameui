// The theme store: which theme and density the page (or a subtree) uses.
// Components read only CSS custom properties, so a switch is attribute writes
// and no rerender. See docs/design/forge-web.md, "Switching" and "Cascade".
//
// Nothing here touches the DOM at import, so it is safe under SSR and in Node.

import { type Accessor, createContext, createSignal, type JSX, splitProps, useContext } from "solid-js";
import { Portal } from "solid-js/web";

/** `desktop` and `touch` force a density; `auto` follows the pointer. */
export type Density = "desktop" | "touch" | "auto";

/** The theme a slug is built on: Overlay, or Forge for Forge and every preset. */
export type ThemeBase = "forge" | "overlay";

const SLUG = /^[a-z][a-z0-9-]*$/;

/** The base theme of `slug`. Presets are built on Forge (gameui's rule). */
export function themeBase(slug: string): ThemeBase {
  return slug === "overlay" ? "overlay" : "forge";
}

function checkSlug(slug: string) {
  if (!SLUG.test(slug)) {
    throw new Error(
      `${JSON.stringify(slug)} is not a theme slug: lowercase letters, digits and hyphens, starting with a letter`,
    );
  }
}

/** Write `slug`'s `data-theme` and `data-theme-base` on `el`. */
export function applyTheme(el: Element, slug: string) {
  checkSlug(slug);
  el.setAttribute("data-theme", slug);
  el.setAttribute("data-theme-base", themeBase(slug));
}

/** Write `density` on `el`; `auto` removes the attribute. */
export function applyDensity(el: Element, density: Density) {
  if (density === "auto") el.removeAttribute("data-density");
  else el.setAttribute("data-density", density);
}

const [theme, setThemeSignal] = createSignal("forge");
const [density, setDensitySignal] = createSignal<Density>("auto");
let rootOverride: Element | undefined;

function documentRoot(): Element | undefined {
  return rootOverride ?? (typeof document === "undefined" ? undefined : document.documentElement);
}

/** The page's theme slug. */
export { theme };

/** The page's density. */
export { density };

/** Switch the page to `slug` (`forge`, `overlay` or a preset's slug). */
export function setTheme(slug: string) {
  checkSlug(slug);
  setThemeSignal(slug);
  const root = documentRoot();
  if (root) applyTheme(root, slug);
}

/** Set the page's density. */
export function setDensity(value: Density) {
  setDensitySignal(value);
  const root = documentRoot();
  if (root) applyDensity(root, value);
}

/**
 * The element `setTheme` and `setDensity` write to, instead of
 * `document.documentElement` (an app mounted in a shadow root or an iframe).
 * `undefined` goes back to the document root.
 */
export function setThemeRootElement(el: Element | undefined) {
  rootOverride = el;
  const root = documentRoot();
  if (!root) return;
  applyTheme(root, theme());
  applyDensity(root, density());
}

const MountContext = createContext<Accessor<HTMLElement | undefined>>(() => undefined);

/** The element popups mount in: the nearest `ThemeRoot`, else `document.body`. */
export function usePopupMount(): Accessor<HTMLElement | undefined> {
  return useContext(MountContext);
}

export interface ThemeRootProps extends JSX.HTMLAttributes<HTMLDivElement> {
  /** The subtree's theme slug. */
  theme: string;
  /** The subtree's density; unset, it inherits the page's. */
  density?: Density;
}

/**
 * A subtree in its own theme (and optionally density). Popups opened inside
 * it (`ForgePortal`) mount inside it, so they take its theme too.
 */
export function ThemeRoot(props: ThemeRootProps) {
  const [local, rest] = splitProps(props, ["theme", "density", "children"]);
  const [el, setEl] = createSignal<HTMLDivElement>();
  const slug = () => {
    checkSlug(local.theme);
    return local.theme;
  };
  return (
    <div
      {...rest}
      ref={setEl}
      data-theme={slug()}
      data-theme-base={themeBase(slug())}
      data-density={local.density && local.density !== "auto" ? local.density : undefined}
    >
      <MountContext.Provider value={el}>{local.children}</MountContext.Provider>
    </div>
  );
}

/** A portal into the nearest `ThemeRoot`, or `document.body` outside one. */
export function ForgePortal(props: { children: JSX.Element }) {
  const mount = usePopupMount();
  return <Portal mount={mount()}>{props.children}</Portal>;
}
