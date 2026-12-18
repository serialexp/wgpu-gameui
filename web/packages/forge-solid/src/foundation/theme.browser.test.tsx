// A popup opened inside a scoped ThemeRoot takes that root's theme, in a real
// browser with the generated sheets. See docs/design/forge-web.md, "Cascade".

import { render } from "@solidjs/testing-library";
import { afterEach, expect, test } from "vitest";
import forgeCss from "../../themes/forge.css?raw";
import overlayCss from "../../themes/overlay.css?raw";
import tokensCss from "../../styles/tokens.css?raw";
import { ForgePortal, ThemeRoot } from "./theme.tsx";

const styles: HTMLStyleElement[] = [];

afterEach(() => {
  for (const style of styles.splice(0)) style.remove();
});

function colour(expression: string, parent: Element = document.body): string {
  const probe = document.createElement("span");
  probe.style.color = expression;
  parent.append(probe);
  const resolved = getComputedStyle(probe).color;
  probe.remove();
  return resolved;
}

test("a portal inside an Overlay root inside Forge is themed Overlay", () => {
  for (const css of [tokensCss, forgeCss, overlayCss]) {
    const style = document.createElement("style");
    style.textContent = css;
    document.head.append(style);
    styles.push(style);
  }
  const { getByTestId } = render(() => (
    <ThemeRoot theme="overlay">
      <ForgePortal>
        <div data-testid="popup" style={{ color: "var(--accent-tick)" }} />
      </ForgePortal>
    </ThemeRoot>
  ));
  const overlayAccent = overlayCss.match(/\s--accent: ([^;]+);/)?.[1] ?? "";
  const forgeAccent = forgeCss.match(/\s--accent: ([^;]+);/)?.[1] ?? "";
  expect(getComputedStyle(getByTestId("popup")).color).toBe(
    colour(`color-mix(in oklab, ${overlayAccent}, white 12%)`),
  );
  expect(colour("var(--accent)")).toBe(colour(forgeAccent));
});
