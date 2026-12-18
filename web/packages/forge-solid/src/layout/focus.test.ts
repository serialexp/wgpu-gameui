import { createRoot } from "solid-js";
import { expect, test } from "vitest";
import { isActivate, ringStyle, useFocusRing } from "./focus.ts";

test("the ring follows :focus-visible and blur", () => {
  createRoot((dispose) => {
    const [ring, handlers] = useFocusRing();
    const focus = (visible: boolean) =>
      handlers.onFocus({
        currentTarget: { matches: () => visible },
      } as unknown as FocusEvent & { currentTarget: Element });
    focus(true);
    expect(ring()).toBe(true);
    handlers.onBlur();
    expect(ring()).toBe(false);
    focus(false);
    expect(ring()).toBe(false);
    // A browser that can't match :focus-visible shows the ring.
    handlers.onFocus({
      currentTarget: {
        matches: () => {
          throw new Error("unsupported");
        },
      },
    } as unknown as FocusEvent & { currentTarget: Element });
    expect(ring()).toBe(true);
    dispose();
  });
});

test("ring styles and activation keys", () => {
  expect(ringStyle(false)).toEqual({ outline: "none" });
  expect(ringStyle(true)).toEqual({ outline: "var(--focus-ring)", outlineOffset: "var(--focus-offset)" });
  expect(ringStyle(true, "tight").outlineOffset).toBe("var(--focus-offset-tight)");
  expect(ringStyle(true, "inset").outlineOffset).toBe("var(--focus-offset-inset)");
  expect(isActivate(new KeyboardEvent("keydown", { key: "Enter" }))).toBe(true);
  expect(isActivate(new KeyboardEvent("keydown", { key: " " }))).toBe(true);
  expect(isActivate(new KeyboardEvent("keydown", { key: "a" }))).toBe(false);
});
