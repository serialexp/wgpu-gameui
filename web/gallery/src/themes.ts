// The themes the gallery offers: Forge, Overlay, and the repository's presets,
// whose sheets `gameui-theme-css --write-checked-in` writes to themes/ (each
// binds [data-theme="<file stem>"]).
import { type Density, density, setDensity, setTheme, theme } from "@aeolun/forge-solid";

const presetSheets = import.meta.glob("./themes/*.css", { eager: true });

export interface GalleryTheme {
  slug: string;
  label: string;
}

export const THEMES: GalleryTheme[] = [
  { slug: "forge", label: "Forge" },
  { slug: "overlay", label: "Overlay" },
  ...Object.keys(presetSheets)
    .map((path) => path.slice("./themes/".length, -".css".length))
    .sort()
    .map((slug) => ({ slug, label: slug })),
];

export const DENSITIES: { value: Density; label: string }[] = [
  { value: "auto", label: "Auto" },
  { value: "desktop", label: "Desktop" },
  { value: "touch", label: "Touch" },
];

const THEME_KEY = "forge-gallery:theme";
const DENSITY_KEY = "forge-gallery:density";

function remember(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Storage is a convenience: without it the choice lasts the visit.
  }
}

function recall(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

/** Switch the page's theme and remember it. */
export function chooseTheme(slug: string) {
  if (!THEMES.some((option) => option.slug === slug)) throw new Error(`no theme ${slug}`);
  setTheme(slug);
  remember(THEME_KEY, slug);
}

/** Switch the page's density and remember it. */
export function chooseDensity(value: Density) {
  setDensity(value);
  remember(DENSITY_KEY, value);
}

/** Restore the remembered theme and density (or apply the defaults). */
export function restoreChoices() {
  const slug = recall(THEME_KEY);
  setTheme(THEMES.some((option) => option.slug === slug) ? (slug as string) : theme());
  const value = recall(DENSITY_KEY);
  setDensity(DENSITIES.find((option) => option.value === value)?.value ?? density());
}
