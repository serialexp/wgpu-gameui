import { fireEvent, render, screen } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { ThemeRoot } from "../foundation/theme.tsx";
import { HoverRef, type HoverRefCard } from "./HoverRef.tsx";
import { ItemSlot, itemAbbrev, itemCount } from "./ItemSlot.tsx";
import { StatBar } from "./StatBar.tsx";
import { placeMarker, WorldMarker } from "./WorldMarker.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

describe("StatBar", () => {
  const fill = (c: HTMLElement) => c.querySelector<HTMLElement>("[data-statbar-fill]") as HTMLElement;

  test("neutral above low, warn below it, danger below critical", () => {
    const [v, setV] = createSignal(180);
    const { container, getByText, unmount } = render(() => (
      <StatBar label="Thirst" value={v()} max={255} low={50} critical={40} />
    ));
    cleanup = unmount;
    expect(getByText("180").style.color).toBe("var(--ink-2)");
    expect(fill(container).style.background).toContain("rgb(205, 213, 220)");
    setV(46);
    expect(getByText("46").style.color).toBe("var(--warn-meta)");
    expect(getByText("Thirst").style.color).toBe("var(--ink-row)");
    setV(28);
    expect(getByText("28").style.color).toBe("var(--danger-text)");
    expect(getByText("Thirst").style.color).toBe("var(--danger-text)");
    expect(Number.parseFloat(fill(container).style.width)).toBeCloseTo((28 / 255) * 100, 3);
    // Two threshold ticks, at low and critical.
    const ticks = Array.from(fill(container).parentElement?.children ?? []).slice(1) as HTMLElement[];
    expect(ticks).toHaveLength(2);
    expect(ticks[0].style.background).toBe("var(--warn-rule)");
    expect(ticks[1].style.background).toBe("var(--danger-rule)");
  });

  test("a fraction reads as a percentage; tone and format override; the fill clamps", () => {
    const frac = render(() => <StatBar value={1.4} />);
    expect(frac.getByText("140%")).toBeInTheDocument();
    expect(fill(frac.container).style.width).toBe("100%");
    // No label: the grid has no label column.
    expect((frac.container.firstElementChild as HTMLElement).style.gridTemplateColumns).toBe("minmax(0px, 1fr) auto");
    frac.unmount();
    const fmt = (v: number) => `${v} / 100`;
    const good = render(() => <StatBar label="Health" value={12} max={100} low={50} tone="good" format={fmt} />);
    expect(good.getByText("12 / 100").style.color).toBe("var(--ink-2)");
    expect(fill(good.container).style.background).toContain("var(--hue-ok)");
    good.unmount();
  });
});

describe("ItemSlot", () => {
  test("abbreviates, counts, and names an empty slot in its tooltip", () => {
    expect(itemAbbrev({ name: "Hand axe" })).toBe("HAND");
    expect(itemAbbrev({ name: "Planks", short: "plnk" })).toBe("PLNK");
    expect(itemAbbrev({ name: "#9 bolt" })).toBe("9BOL");
    expect(itemCount(999)).toBe("999");
    expect(itemCount(12500)).toBe("12k");
    const onClick = vi.fn();
    const filled = render(() => <ItemSlot item={{ name: "Planks", count: 24 }} onClick={onClick} />);
    expect(filled.getByText("PLAN")).toBeInTheDocument();
    expect(filled.getByText("24")).toBeInTheDocument();
    fireEvent.click(filled.getByTitle("Planks"));
    expect(onClick).toHaveBeenCalledTimes(1);
    filled.unmount();
    const single = render(() => <ItemSlot item={{ name: "Bread", icon: "bread", count: 1 }} selected />);
    expect(single.container.querySelector(".ph-fill.ph-bread")).not.toBeNull();
    expect(single.queryByText("1")).toBeNull();
    expect(single.getByTitle("Bread").style.border).toContain("var(--accent)");
    single.unmount();
    const empty = render(() => <ItemSlot slot="Torso" />);
    expect(empty.getByTitle("Torso: empty")).toBeInTheDocument();
    expect(empty.getByText("Tors")).toBeInTheDocument();
    empty.unmount();
    const off = render(() => <ItemSlot item={{ name: "Locked", icon: "lock" }} disabled />);
    expect((off.getByTitle("Locked") as HTMLButtonElement).disabled).toBe(true);
    off.unmount();
  });
});

describe("WorldMarker", () => {
  const B = { width: 340, height: 300 };

  test("placeMarker: on screen above the point; off screen clamped with the arrow toward it", () => {
    expect(placeMarker(100, 150, B, 16, 20)).toEqual({ off: false, cx: 100, cy: 150, ang: 0, bx: 90, by: 122 });
    const right = placeMarker(500, 150, B, 16, 20);
    expect(right).toMatchObject({ off: true, cx: 324, cy: 150, ang: 0, bx: 314, by: 140 });
    const upLeft = placeMarker(-60, -60, B, 16, 20);
    expect(upLeft.cx).toBe(16);
    expect(upLeft.cy).toBe(16);
    expect(upLeft.ang).toBeCloseTo(-Math.PI * 0.75, 6);
    // Too near the top for the badge above it counts as off screen.
    expect(placeMarker(100, 30, B, 16, 20).off).toBe(true);
    // No bounds: never clamps.
    expect(placeMarker(5000, 5000, undefined, 16, 20).off).toBe(false);
  });

  test("swaps stem for arrow as the point leaves; hover shows the label, off-screen note and click hint", () => {
    const [x, setX] = createSignal(100);
    const onClick = vi.fn();
    const { container, getByLabelText, getByText, queryByText, unmount } = render(() => (
      <WorldMarker x={x()} y={150} bounds={B} label="No crop assigned" detail="Field 2" onClick={onClick} />
    ));
    cleanup = unmount;
    expect(container.querySelector("[data-marker-stem]")).not.toBeNull();
    expect(container.querySelector("[data-marker-arrow]")).toBeNull();
    const badge = getByLabelText("No crop assigned");
    fireEvent.mouseEnter(badge);
    expect(getByText("Field 2")).toBeInTheDocument();
    expect(queryByText("Off screen", { exact: false })).toBeNull();
    setX(600);
    expect(container.querySelector("[data-marker-stem]")).toBeNull();
    expect(container.querySelector("[data-marker-arrow]")).not.toBeNull();
    expect(getByText("Off screen · click to go")).toBeInTheDocument();
    // Near the right edge the tooltip opens leftward.
    expect(getByText("No crop assigned").parentElement?.style.right).toBe(`${-314 + 8}px`);
    fireEvent.click(badge);
    expect(onClick).toHaveBeenCalledTimes(1);
    fireEvent.mouseLeave(badge);
    expect(queryByText("Field 2")).toBeNull();
  });

  test("tracking a moving point patches position, mounts nothing", () => {
    const [x, setX] = createSignal(50);
    const { container, unmount } = render(() => <WorldMarker x={x()} y={150} bounds={B} />);
    cleanup = unmount;
    const seen: MutationRecord[] = [];
    const mo = new MutationObserver((list) => seen.push(...list));
    mo.observe(container, { subtree: true, childList: true });
    for (let i = 0; i < 100; i++) setX(50 + i * 2);
    mo.takeRecords().forEach((r) => seen.push(r));
    mo.disconnect();
    expect(seen).toHaveLength(0);
  });
});

describe("HoverRef", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());
  const tips = () => Array.from(document.querySelectorAll('[role="tooltip"]'));

  const OAK: HoverRefCard = {
    title: "Oak",
    subtitle: "Resource · Wood",
    icon: "tree",
    stats: [["Stock", "1,240", "good"]],
    meters: [{ label: "Growth", value: 0.4 }],
    footer: "Slow to regrow.",
  };

  test("opens after the delay, survives the 120ms grace into the card, closes after leaving both", () => {
    const { getByText, unmount } = render(() => (
      <p>
        A <HoverRef card={OAK}>oak</HoverRef> tree.
      </p>
    ));
    cleanup = unmount;
    const term = getByText("oak");
    fireEvent.mouseEnter(term);
    vi.advanceTimersByTime(200);
    expect(tips()).toHaveLength(0);
    vi.advanceTimersByTime(30);
    expect(tips()).toHaveLength(1);
    expect(term.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByText("Resource · Wood")).toBeInTheDocument();
    expect(screen.getByText("1,240").style.color).toBe("var(--ok)");
    expect(screen.getByText("Growth")).toBeInTheDocument();
    fireEvent.mouseLeave(term);
    vi.advanceTimersByTime(80);
    fireEvent.mouseEnter(tips()[0]);
    vi.advanceTimersByTime(500);
    expect(tips()).toHaveLength(1);
    fireEvent.mouseLeave(tips()[0]);
    vi.advanceTimersByTime(119);
    expect(tips()).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(tips()).toHaveLength(0);
  });

  test("click pins; Escape and the pin button unpin; focus opens at once and Enter pins", () => {
    const onClick = vi.fn();
    const { getByText, unmount } = render(() => (
      <HoverRef card={OAK} onClick={onClick}>
        oak
      </HoverRef>
    ));
    cleanup = unmount;
    const term = getByText("oak");
    fireEvent.click(term);
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(screen.getByTitle("Unpin (Esc)")).toBeInTheDocument();
    vi.advanceTimersByTime(1000);
    expect(tips()).toHaveLength(1);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(tips()).toHaveLength(0);
    fireEvent.click(term);
    fireEvent.click(screen.getByTitle("Unpin (Esc)"));
    expect(tips()).toHaveLength(0);
    fireEvent.focus(term);
    expect(tips()).toHaveLength(1);
    expect(screen.queryByTitle("Unpin (Esc)")).toBeNull();
    fireEvent.keyDown(term, { key: "Enter" });
    expect(screen.getByTitle("Unpin (Esc)")).toBeInTheDocument();
    fireEvent.blur(term);
    vi.advanceTimersByTime(500);
    expect(tips()).toHaveLength(1);
  });

  test("a nested term holds its ancestors open while its own card is up", () => {
    const AXE: HoverRefCard = {
      title: "Hand axe",
      body: () => (
        <>
          handle of <HoverRef card={OAK}>oak</HoverRef>
        </>
      ),
    };
    const { getByText, unmount } = render(() => <HoverRef card={AXE}>axe</HoverRef>);
    cleanup = unmount;
    fireEvent.mouseEnter(getByText("axe"));
    vi.advanceTimersByTime(220);
    const outer = tips()[0];
    fireEvent.mouseLeave(getByText("axe"));
    fireEvent.mouseEnter(outer);
    const inner = screen.getByText("oak");
    fireEvent.mouseEnter(inner);
    vi.advanceTimersByTime(220);
    expect(tips()).toHaveLength(2);
    // Into the child's card: the parent's card is left, but the child holds it.
    fireEvent.mouseLeave(inner);
    fireEvent.mouseLeave(outer);
    fireEvent.mouseEnter(tips()[1]);
    vi.advanceTimersByTime(1000);
    expect(tips()).toHaveLength(2);
    // The parent's own grace ran out while it was held, so when the pointer leaves the child's
    // card both close together.
    fireEvent.mouseLeave(tips()[1]);
    vi.advanceTimersByTime(119);
    expect(tips()).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(tips()).toHaveLength(0);
  });

  test("a held parent stays while the pointer is back on it", () => {
    const AXE: HoverRefCard = { title: "Hand axe", body: () => <HoverRef card={OAK}>oak</HoverRef> };
    const { getByText, unmount } = render(() => <HoverRef card={AXE}>axe</HoverRef>);
    cleanup = unmount;
    fireEvent.mouseEnter(getByText("axe"));
    vi.advanceTimersByTime(220);
    fireEvent.mouseLeave(getByText("axe"));
    const outer = tips()[0];
    fireEvent.mouseEnter(outer);
    const inner = screen.getByText("oak");
    fireEvent.mouseEnter(inner);
    vi.advanceTimersByTime(220);
    fireEvent.mouseLeave(inner);
    vi.advanceTimersByTime(120);
    expect(tips()).toHaveLength(1);
    expect(tips()[0]).toBe(outer);
  });

  test("content renders lazily on open, and the card mounts in the nearest ThemeRoot", () => {
    const content = vi.fn(() => <b>lazy body</b>);
    const { getByText, container, unmount } = render(() => (
      <ThemeRoot theme="overlay">
        <HoverRef content={content}>term</HoverRef>
      </ThemeRoot>
    ));
    cleanup = unmount;
    expect(content).not.toHaveBeenCalled();
    fireEvent.focus(getByText("term"));
    expect(content).toHaveBeenCalledTimes(1);
    const root = container.querySelector('[data-theme="overlay"]') as HTMLElement;
    expect(root.contains(getByText("lazy body"))).toBe(true);
  });
});
