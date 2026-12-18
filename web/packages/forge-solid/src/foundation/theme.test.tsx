import { render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, test } from "vitest";
import {
  applyDensity,
  density,
  ForgePortal,
  setDensity,
  setTheme,
  setThemeRootElement,
  theme,
  themeBase,
  ThemeRoot,
} from "./theme.tsx";

const root = document.documentElement;

afterEach(() => {
  setThemeRootElement(undefined);
  for (const name of ["data-theme", "data-theme-base", "data-density"]) root.removeAttribute(name);
});

describe("the page store", () => {
  // First, before any test writes: importing must not touch the DOM.
  test("importing writes nothing", () => {
    expect(root.hasAttribute("data-theme")).toBe(false);
    expect(root.hasAttribute("data-density")).toBe(false);
    expect(theme()).toBe("forge");
    expect(density()).toBe("auto");
  });

  test("setTheme writes the slug and its base", () => {
    setTheme("overlay");
    expect(root.getAttribute("data-theme")).toBe("overlay");
    expect(root.getAttribute("data-theme-base")).toBe("overlay");
    setTheme("aldermoor-hearth");
    expect(theme()).toBe("aldermoor-hearth");
    expect(root.getAttribute("data-theme-base")).toBe("forge");
    setTheme("forge");
  });

  test("a bad slug is refused and changes nothing", () => {
    setTheme("overlay");
    for (const bad of ["", "Overlay", "2x", "a b", 'x"]']) {
      expect(() => setTheme(bad)).toThrow(/not a theme slug/);
    }
    expect(theme()).toBe("overlay");
    expect(root.getAttribute("data-theme")).toBe("overlay");
    setTheme("forge");
  });

  test("auto density removes the attribute", () => {
    setDensity("touch");
    expect(root.getAttribute("data-density")).toBe("touch");
    setDensity("desktop");
    expect(root.getAttribute("data-density")).toBe("desktop");
    setDensity("auto");
    expect(root.hasAttribute("data-density")).toBe(false);
    expect(density()).toBe("auto");
  });

  test("another root element gets the current theme and density", () => {
    setTheme("overlay");
    setDensity("touch");
    const host = document.createElement("div");
    setThemeRootElement(host);
    expect(host.getAttribute("data-theme")).toBe("overlay");
    expect(host.getAttribute("data-density")).toBe("touch");
    setTheme("forge");
    expect(host.getAttribute("data-theme")).toBe("forge");
    // The document root is left alone.
    expect(root.getAttribute("data-theme")).toBe("overlay");
    setDensity("auto");
  });

  test("bases and density helpers", () => {
    expect(themeBase("overlay")).toBe("overlay");
    expect(themeBase("forge")).toBe("forge");
    expect(themeBase("ember")).toBe("forge");
    const el = document.createElement("div");
    applyDensity(el, "touch");
    applyDensity(el, "auto");
    expect(el.hasAttribute("data-density")).toBe(false);
  });
});

describe("ThemeRoot", () => {
  test("marks its subtree and mounts popups inside it", () => {
    const { getByTestId } = render(() => (
      <>
        <ThemeRoot theme="overlay" density="touch" data-testid="scoped">
          <ForgePortal>
            <span data-testid="inside" />
          </ForgePortal>
        </ThemeRoot>
        <ForgePortal>
          <span data-testid="outside" />
        </ForgePortal>
      </>
    ));
    const scoped = getByTestId("scoped");
    expect(scoped.getAttribute("data-theme")).toBe("overlay");
    expect(scoped.getAttribute("data-theme-base")).toBe("overlay");
    expect(scoped.getAttribute("data-density")).toBe("touch");
    expect(scoped.contains(getByTestId("inside"))).toBe(true);
    // Outside any ThemeRoot the popup goes to document.body, beyond the
    // render container, so it is found through `screen`.
    const outside = screen.getByTestId("outside");
    expect(scoped.contains(outside)).toBe(false);
    expect(document.body.contains(outside)).toBe(true);
  });

  test("auto density sets no attribute", () => {
    const { getByTestId } = render(() => <ThemeRoot theme="ember" density="auto" data-testid="r" />);
    const el = getByTestId("r");
    expect(el.getAttribute("data-theme-base")).toBe("forge");
    expect(el.hasAttribute("data-density")).toBe(false);
  });
});
