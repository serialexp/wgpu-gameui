// sx's output as the browser applies it through Solid's `style`, including a
// property that disappears on update.

import { render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { expect, test } from "vitest";
import { sx } from "./sx.ts";

test("computed styles follow React's rules, and updates remove dropped properties", () => {
  const [wide, setWide] = createSignal(true);
  const { getByTestId } = render(() => (
    <div
      data-testid="box"
      style={sx(
        { width: 40, height: 10, opacity: 0.5, zIndex: 2, position: "relative", "--gap": 6 },
        wide() && { paddingLeft: 3 },
      )}
    />
  ));
  const box = getByTestId("box");
  const computed = getComputedStyle(box);
  expect(computed.width).toBe("40px");
  expect(computed.opacity).toBe("0.5");
  expect(computed.zIndex).toBe("2");
  expect(computed.paddingLeft).toBe("3px");
  expect(computed.getPropertyValue("--gap").trim()).toBe("6");
  setWide(false);
  expect(getComputedStyle(box).paddingLeft).toBe("0px");
});
