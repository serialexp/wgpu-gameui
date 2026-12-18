// @aeolun/forge-solid: Forge as SolidJS components.
// See docs/design/forge-web.md.

export {
  applyDensity,
  applyTheme,
  type Density,
  density,
  ForgePortal,
  setDensity,
  setTheme,
  setThemeRootElement,
  type ThemeBase,
  ThemeRoot,
  type ThemeRootProps,
  theme,
  themeBase,
  usePopupMount,
} from "./foundation/theme.tsx";
export { hyphenate, type SxStyle, type SxValue, sx } from "./foundation/sx.ts";
export { useDrag } from "./forms/useDrag.ts";
export { type FocusRingHandlers, isActivate, type RingFit, ringStyle, useFocusRing } from "./layout/focus.ts";
export {
  type PlacementOptions,
  type PlacementSide,
  useSheetPlacement,
} from "./layout/placement.ts";
