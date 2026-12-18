import { render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test } from "vitest";
import { Cursor, ForgeCursors } from "./Cursor.tsx";
import { CURSORS, type CursorName, cursorSvg } from "./cursors.ts";

describe("ForgeCursors", () => {
  test("the groups cover every cursor exactly once", () => {
    const grouped = ForgeCursors.groups.flatMap(([, names]) => names);
    expect(grouped.sort()).toEqual([...ForgeCursors.names].sort());
    expect(ForgeCursors.names).toHaveLength(35);
  });

  test("a tint colours arrow and hand bodies only; unknown names fall back to the arrow", () => {
    expect(cursorSvg("default", "#ff0000")).toContain('<g fill="#ff0000">');
    expect(cursorSvg("place", "#ff0000")).not.toContain("#ff0000");
    expect(cursorSvg("place")).toContain(`<g fill="${CURSORS.place.fill}">`);
    expect(ForgeCursors.hotspot("nope" as CursorName)).toEqual([4, 3]);
    expect(ForgeCursors.css("nope" as CursorName)).toBe(ForgeCursors.css("default"));
  });
});

describe("Cursor", () => {
  test("puts the hotspot on the point at any scale and chips the label in the player's colour", () => {
    const { container, getByText, unmount } = render(() => (
      <Cursor name="pointer" x={100} y={50} scale={2} colour="#ff8800" label="Wren" />
    ));
    const box = container.firstElementChild as HTMLElement;
    expect(box.style.left).toBe(`${100 - 13 * 2}px`);
    expect(box.style.top).toBe(`${50 - 3 * 2}px`);
    expect(box.style.width).toBe("64px");
    const img = box.querySelector("img") as HTMLImageElement;
    expect(decodeURIComponent(img.src)).toContain('<g fill="#ff8800">');
    expect(getByText("Wren").style.background).toBe("rgb(255, 136, 0)");
    expect(getByText("Wren").style.left).toBe(`${(13 + 14) * 2}px`);
    unmount();
  });

  test("following the pointer patches left/top only: no new image, no nodes", () => {
    const [p, setP] = createSignal({ x: 0, y: 0 });
    const { container, unmount } = render(() => <Cursor name="place" x={p().x} y={p().y} label="Cottage" />);
    const seen: MutationRecord[] = [];
    const mo = new MutationObserver((list) => seen.push(...list));
    mo.observe(container, { subtree: true, childList: true, attributes: true });
    for (let i = 1; i <= 100; i++) setP({ x: i, y: i * 2 });
    mo.takeRecords().forEach((r) => seen.push(r));
    mo.disconnect();
    expect(seen.filter((r) => r.type === "childList")).toHaveLength(0);
    // Only the positioned box is written; the image and the chip are untouched.
    expect(seen.length).toBeGreaterThan(0);
    expect(seen.every((r) => r.target === container.firstElementChild && r.attributeName === "style")).toBe(true);
    unmount();
  });
});
