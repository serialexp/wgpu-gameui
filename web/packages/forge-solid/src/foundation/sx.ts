// React's inline-style semantics on Solid's `style`, so ports keep upstream's
// style objects as written. See docs/design/forge-web.md, "Porting rules".
//
// The rules are React DOM's (react-dom-bindings: CSSPropertyOperations,
// hyphenateStyleName, isUnitlessNumber):
// - camelCase names are hyphenated (`MozX` → `-moz-x`, `msX` → `-ms-x`);
//   kebab-case and `--custom` names pass through.
// - `null`, `undefined`, booleans and `''` drop the property.
// - A non-zero number gets `px`, except on React's unitless properties and on
//   custom properties.
// - Strings are trimmed.

import type { JSX } from "solid-js";

export type SxValue = string | number | boolean | null | undefined;

/** A style object in React's form (camelCase or kebab-case names). */
export type SxStyle = { readonly [name: string]: SxValue };

/** React DOM's `unitlessNumbers`, camelCase as React lists them. */
const UNITLESS_CAMEL = [
  "animationIterationCount",
  "aspectRatio",
  "borderImageOutset",
  "borderImageSlice",
  "borderImageWidth",
  "boxFlex",
  "boxFlexGroup",
  "boxOrdinalGroup",
  "columnCount",
  "columns",
  "flex",
  "flexGrow",
  "flexPositive",
  "flexShrink",
  "flexNegative",
  "flexOrder",
  "gridArea",
  "gridRow",
  "gridRowEnd",
  "gridRowSpan",
  "gridRowStart",
  "gridColumn",
  "gridColumnEnd",
  "gridColumnSpan",
  "gridColumnStart",
  "fontWeight",
  "lineClamp",
  "lineHeight",
  "opacity",
  "order",
  "orphans",
  "scale",
  "tabSize",
  "widows",
  "zIndex",
  "zoom",
  "fillOpacity",
  "floodOpacity",
  "stopOpacity",
  "strokeDasharray",
  "strokeDashoffset",
  "strokeMiterlimit",
  "strokeOpacity",
  "strokeWidth",
  "MozAnimationIterationCount",
  "MozBoxFlex",
  "MozBoxFlexGroup",
  "MozLineClamp",
  "msAnimationIterationCount",
  "msFlex",
  "msZoom",
  "msFlexGrow",
  "msFlexNegative",
  "msFlexOrder",
  "msFlexPositive",
  "msFlexShrink",
  "msGridColumn",
  "msGridColumnSpan",
  "msGridRow",
  "msGridRowSpan",
  "WebkitAnimationIterationCount",
  "WebkitBoxFlex",
  "WebKitBoxFlexGroup",
  "WebkitBoxOrdinalGroup",
  "WebkitColumnCount",
  "WebkitColumns",
  "WebkitFlex",
  "WebkitFlexGrow",
  "WebkitFlexPositive",
  "WebkitFlexShrink",
  "WebkitLineClamp",
];

/** React DOM's `hyphenateStyleName`. */
export function hyphenate(name: string): string {
  return name
    .replace(/([A-Z])/g, "-$1")
    .toLowerCase()
    .replace(/^ms-/, "-ms-");
}

/** The unitless set by CSS name, so kebab-case input is judged the same. */
const UNITLESS = new Set(UNITLESS_CAMEL.map(hyphenate));

interface Name {
  css: string;
  unitless: boolean;
}

const names = new Map<string, Name>();

function resolve(name: string): Name {
  let found = names.get(name);
  if (!found) {
    const css = name.startsWith("--") ? name : hyphenate(name);
    found = { css, unitless: css.startsWith("--") || UNITLESS.has(css) };
    names.set(name, found);
  }
  return found;
}

/**
 * One Solid style object from React-form `styles`, later ones winning (so a
 * consumer's `style` prop passed last overrides a component's defaults).
 */
export function sx(...styles: (SxStyle | null | undefined | false)[]): JSX.CSSProperties {
  const out: Record<string, string> = {};
  for (const style of styles) {
    if (!style) continue;
    for (const name in style) {
      const value = style[name];
      const { css, unitless } = resolve(name);
      if (value == null || typeof value === "boolean" || value === "") {
        delete out[css];
      } else if (typeof value === "number") {
        out[css] = value !== 0 && !unitless ? `${value}px` : String(value);
      } else {
        out[css] = value.trim();
      }
    }
  }
  return out;
}
