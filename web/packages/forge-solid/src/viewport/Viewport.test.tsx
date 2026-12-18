import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { afterEach, describe, expect, test, vi } from "vitest";
import { HudBar, HudKey, HudSelect } from "./HudBar.tsx";
import { type TransformEvent, TransformGizmo, type TransformGizmoProps } from "./TransformGizmo.tsx";
import { MeasureLine, SelectionMarquee, TransformReadout, ViewportStats, type ViewportStatsRow } from "./TransformReadout.tsx";
import { project, ViewGizmo } from "./ViewGizmo.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const SHADING = [
  { value: "lit", label: "Lit", shortcut: "Alt 1" },
  { value: "wire", label: "Wireframe" },
  { value: "lightmap", label: "Lightmap density", short: "Density" },
];

function hudSelect(up = false) {
  const [v, setV] = createSignal("lit");
  const onChange = vi.fn(setV);
  const result = render(() => (
    <div>
      <HudBar>
        <HudSelect title="Shading" caption="Mode" value={v()} options={SHADING} onChange={onChange} up={up} />
        <HudKey title="Grid">#</HudKey>
      </HudBar>
      <p>outside</p>
    </div>
  ));
  cleanup = result.unmount;
  const bar = result.container.firstElementChild?.firstElementChild as HTMLElement;
  return { ...result, v, onChange, bar };
}

describe("HudSelect", () => {
  test("shows the value's label (or short), opens its radio sheet and reports the pick", () => {
    const { getByText, queryByText, onChange, v } = hudSelect();
    expect(getByText("Mode")).toBeInTheDocument();
    fireEvent.click(getByText("Lit"));
    expect(getByText("Shading")).toBeInTheDocument();
    expect(getByText("Alt 1")).toBeInTheDocument();
    fireEvent.click(getByText("Lightmap density"));
    expect(onChange).toHaveBeenCalledWith("lightmap");
    expect(queryByText("Shading")).toBeNull();
    expect(v()).toBe("lightmap");
    expect(getByText("Density")).toBeInTheDocument();
  });

  test("lifts its bar above sibling HUD while open", () => {
    const { getByText, bar } = hudSelect();
    expect(bar.style.zIndex).toBe("var(--z-overlay)");
    fireEvent.click(getByText("Lit"));
    expect(bar.style.zIndex).toBe("var(--z-sheet)");
    fireEvent.click(getByText("Wireframe"));
    expect(bar.style.zIndex).toBe("var(--z-overlay)");
  });

  test("Escape or a press outside closes it; a press inside does not", () => {
    const { getByText, queryByText } = hudSelect();
    fireEvent.click(getByText("Lit"));
    fireEvent.mouseDown(getByText("Wireframe"));
    expect(getByText("Shading")).toBeInTheDocument();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(queryByText("Shading")).toBeNull();
    fireEvent.click(getByText("Lit"));
    fireEvent.mouseDown(getByText("outside"));
    expect(queryByText("Shading")).toBeNull();
  });

  test("up opens the sheet above the key", () => {
    const { getByText } = hudSelect(true);
    fireEvent.click(getByText("Lit"));
    let holder = getByText("Shading") as HTMLElement;
    while (holder.style.left !== "0px" || holder.style.position !== "absolute") holder = holder.parentElement as HTMLElement;
    expect(holder.style.bottom).toBe("calc(100% + 5px)");
    expect(holder.style.top).toBe("");
  });
});

describe("TransformReadout", () => {
  test("a constrained move shows only the constrained axes, signed, in metres", () => {
    const { container, getByText, queryByText } = render(() => (
      <TransformReadout mode="move" axis="xz" values={[2.5, 1, -0.125]} snap="0.5 m" />
    ));
    expect(getByText("Move")).toBeInTheDocument();
    expect(getByText("snap 0.5 m")).toBeInTheDocument();
    expect(container.textContent).toContain("+2.50");
    expect(container.textContent).toContain("−0.13");
    expect(container.textContent).not.toContain("+1.00");
    expect(queryByText("free")).toBeNull();
    expect(container.textContent).toContain("X Y Z axis");
  });

  test("rotate and scale default their units; typed entry replaces the values", () => {
    const rot = render(() => <TransformReadout mode="rotate" axis="y" values={[-37.5]} />);
    expect(rot.container.textContent).toContain("−37.50°");
    rot.unmount();
    const scale = render(() => <TransformReadout mode="scale" values={[1.25]} />);
    expect(scale.container.textContent).toContain("1.25×");
    expect(scale.getByText("free")).toBeInTheDocument();
    scale.unmount();
    const typed = render(() => <TransformReadout mode="move" axis="x" values={[9, 0, 0]} typed="3.5" />);
    expect(typed.container.textContent).toContain("3.5");
    expect(typed.container.textContent).not.toContain("+9.00");
    expect(typed.container.textContent).toContain("Enter apply · Esc cancel");
    typed.unmount();
  });

  test("values change in place: a drag frame patches text, mounts nothing", () => {
    const [v, setV] = createSignal([0, 0, 0]);
    const { container, unmount } = render(() => <TransformReadout values={v()} />);
    cleanup = unmount;
    const seen: MutationRecord[] = [];
    const mo = new MutationObserver((list) => seen.push(...list));
    mo.observe(container, { subtree: true, childList: true, characterData: true });
    for (let i = 1; i <= 50; i++) setV([i / 10, -i / 10, 0]);
    mo.takeRecords().forEach((r) => seen.push(r));
    mo.disconnect();
    expect(container.textContent).toContain("+5.00");
    expect(seen.filter((r) => r.type === "childList")).toHaveLength(0);
  });
});

describe("SelectionMarquee and MeasureLine", () => {
  test("the badge sits past the drag's far corner, whichever way it was dragged", () => {
    const { getByText, container } = render(() => (
      <SelectionMarquee x0={300} y0={200} x1={100} y1={150} mode="subtract" count={1} />
    ));
    const box = container.firstElementChild as HTMLElement;
    expect(box.style.left).toBe("100px");
    expect(box.style.top).toBe("150px");
    expect(box.style.width).toBe("200px");
    expect(box.style.border).toContain("dashed");
    const badge = getByText("1 object");
    expect(badge.style.right).toBe("100%");
    expect(badge.style.bottom).toBe("100%");
    expect(getByText("−")).toBeInTheDocument();
  });

  test("snapped ends draw as diamonds and the pill sits at the midpoint", () => {
    const { container, getByText } = render(() => (
      <MeasureLine a={{ x: 0, y: 0 }} b={{ x: 30, y: 40 }} label="4.25 m" snapped={[true, false]} />
    ));
    const spans = container.firstElementChild?.children as HTMLCollectionOf<HTMLElement>;
    expect(spans[0].style.width).toBe("50px");
    expect(spans[1].style.transform).toBe("rotate(45deg)");
    expect(spans[2].style.transform).toBe("none");
    expect(getByText("4.25 m").style.left).toBe("15px");
    expect(getByText("4.25 m").style.top).toBe("20px");
  });
});

describe("ViewportStats", () => {
  test("a row over budget turns amber", () => {
    const rows: ViewportStatsRow[] = [
      { label: "draws", value: 1204 },
      { label: "tris", value: 96512, budget: 80000 },
      { label: "mem", value: "1.2 GB", warn: true },
    ];
    const { getByText } = render(() => <ViewportStats title="Stats" rows={rows} />);
    expect(getByText("draws").style.color).toBe("var(--ink-caption)");
    expect(getByText("tris").style.color).toBe("var(--warn-meta)");
    expect(getByText("mem").style.color).toBe("var(--warn-meta)");
    expect(getByText("96,512")).toBeInTheDocument();
    expect(getByText("/ 80,000", { exact: false })).toBeInTheDocument();
  });

  test("a fresh rows array per frame patches text in place", () => {
    const [n, setN] = createSignal(0);
    const rows = () => [
      { label: "frame", value: `${n()} ms` },
      { label: "tris", value: n() * 1000, budget: 80000 },
    ];
    const { container, unmount } = render(() => <ViewportStats rows={rows()} />);
    cleanup = unmount;
    const seen: MutationRecord[] = [];
    const mo = new MutationObserver((list) => seen.push(...list));
    mo.observe(container, { subtree: true, childList: true, characterData: true });
    for (let i = 1; i <= 60; i++) setN(i);
    mo.takeRecords().forEach((r) => seen.push(r));
    mo.disconnect();
    expect(container.textContent).toContain("60 ms");
    expect(seen.filter((r) => r.type === "childList")).toHaveLength(0);
  });
});

describe("ViewGizmo", () => {
  const knobs = (c: HTMLElement) => Array.from(c.querySelectorAll<HTMLElement>("[title^='View along']"));

  test("knobs paint back to front and keep their nodes when the camera turns", () => {
    const [yaw, setYaw] = createSignal(35);
    const { container, unmount } = render(() => <ViewGizmo yaw={yaw()} pitch={25} />);
    cleanup = unmount;
    const order = (y: number) =>
      ["+x", "-x", "+y", "-y", "+z", "-z"]
        .map((k) => {
          const s = k[0] === "+" ? 1 : -1;
          const v = [0, 0, 0];
          v["xyz".indexOf(k[1])] = s;
          return { k, d: project(v, y, 25).d };
        })
        .sort((a, b) => a.d - b.d)
        .map((e) => `View along ${e.k.toUpperCase()}`);
    expect(knobs(container).map((k) => k.title)).toEqual(order(35));
    const before = new Set(knobs(container));
    setYaw(215);
    expect(knobs(container).map((k) => k.title)).toEqual(order(215));
    expect(knobs(container).every((k) => before.has(k))).toBe(true);
  });

  test("a click on a knob snaps; a drag orbits by 0.6° per pixel and does not snap", () => {
    const onSnap = vi.fn();
    const onOrbit = vi.fn();
    const onToggleOrtho = vi.fn();
    const { container, getByText, unmount } = render(() => (
      <ViewGizmo onSnap={onSnap} onOrbit={onOrbit} onToggleOrtho={onToggleOrtho} view="Top" />
    ));
    cleanup = unmount;
    const plusX = knobs(container).find((k) => k.title === "View along +X") as HTMLElement;
    fireEvent.mouseEnter(plusX);
    fireEvent.mouseDown(plusX, { button: 0, clientX: 10, clientY: 10 });
    fireEvent.mouseUp(window);
    expect(onSnap).toHaveBeenCalledWith("+x");
    fireEvent.mouseDown(plusX, { button: 0, clientX: 10, clientY: 10 });
    fireEvent.mouseMove(window, { clientX: 11, clientY: 10 });
    expect(onOrbit).not.toHaveBeenCalled();
    fireEvent.mouseMove(window, { clientX: 20, clientY: 15 });
    expect(onOrbit).toHaveBeenLastCalledWith(6, 3);
    fireEvent.mouseUp(window);
    expect(onSnap).toHaveBeenCalledTimes(1);
    expect(getByText("Top · Persp")).toBeInTheDocument();
    fireEvent.click(getByText("Top · Persp"));
    expect(onToggleOrtho).toHaveBeenCalledTimes(1);
  });
});

describe("TransformGizmo", () => {
  // Camera straight down -Z: screen right = +X, screen up = +Y, +Z points at the viewer.
  function gizmo(extra: Partial<TransformGizmoProps> = {}) {
    const events: TransformEvent[] = [];
    const onTransform = (e: TransformEvent) => events.push(e);
    const result = render(() => <TransformGizmo yaw={0} pitch={0} onTransform={onTransform} {...extra} />);
    cleanup = result.unmount;
    const handle = (h: string) => result.container.querySelector(`[data-gizmo-handle="${h}"]`) as Element;
    const drag = (h: string, path: [number, number][]) => {
      fireEvent.mouseDown(handle(h), { button: 0, clientX: path[0][0], clientY: path[0][1] });
      for (const [x, y] of path.slice(1)) fireEvent.mouseMove(window, { clientX: x, clientY: y });
      fireEvent.mouseUp(window);
    };
    const last = () => events[events.length - 1];
    const lastDrag = () => events.filter((e) => e.phase === "drag").at(-1) as TransformEvent;
    return { ...result, events, handle, drag, last, lastDrag };
  }
  const close = (v: number | number[], want: number[]) =>
    (v as number[]).forEach((n, i) => expect(n).toBeCloseTo(want[i], 6));

  test("an axis drag projects the pointer onto the axis; world units come from unitsPerPx", () => {
    const g = gizmo();
    g.drag("x", [
      [0, 0],
      [50, 30],
    ]);
    expect(g.events[0]).toEqual({ phase: "start", mode: "move", handle: "x", value: [0, 0, 0] });
    close(g.lastDrag().value, [1, 0, 0]);
    expect(g.last().phase).toBe("end");
    close(g.last().value, [1, 0, 0]);
    g.drag("y", [
      [0, 0],
      [10, -50],
    ]);
    close(g.lastDrag().value, [0, 1, 0]);
  });

  test("an axis pointing at the camera does not move", () => {
    const g = gizmo();
    g.drag("z", [
      [0, 0],
      [40, 40],
    ]);
    close(g.lastDrag().value, [0, 0, 0]);
  });

  test("plane and free drags solve both axes; snap rounds to the step", () => {
    const g = gizmo({ snap: { move: 0.5 } });
    // The XY plane is face-on; XZ and YZ are edge-on and not drawn.
    expect(g.handle("xz")).toBeNull();
    g.drag("xy", [
      [0, 0],
      [60, -40],
    ]);
    close(g.lastDrag().value, [1, 1, 0]);
    g.drag("free", [
      [0, 0],
      [-38, 0],
    ]);
    close(g.lastDrag().value, [-1, 0, 0]);
  });

  test("scale: an axis handle scales along it, the centre scales uniformly", () => {
    const g = gizmo({ mode: "scale" });
    expect(g.events).toHaveLength(0);
    g.drag("x", [
      [0, 0],
      [92, 0],
    ]);
    expect(g.events[0].value).toEqual([1, 1, 1]);
    close(g.lastDrag().value, [2, 1, 1]);
    g.drag("uniform", [
      [0, 0],
      [23, -23],
    ]);
    close(g.lastDrag().value, [1.5, 1.5, 1.5]);
    g.drag("uniform", [
      [0, 0],
      [-500, 0],
    ]);
    close(g.lastDrag().value, [0.01, 0.01, 0.01]);
  });

  test("rotate unwraps past a half turn instead of jumping back", () => {
    const g = gizmo({ mode: "rotate" });
    // jsdom boxes are empty, so the pivot is at the client origin.
    g.drag("view", [
      [100, 0],
      [0, 100],
      [-100, 1],
      [0, -100],
      [100, -1],
    ]);
    expect(g.events[0].value).toBe(0);
    expect(g.lastDrag().value as number).toBeCloseTo(-359.4, 0);
  });

  test("a drag sets the grabbing cursor on the page and restores it", () => {
    document.body.style.cursor = "crosshair";
    const g = gizmo();
    fireEvent.mouseDown(g.handle("x"), { button: 0, clientX: 0, clientY: 0 });
    expect(document.body.style.cursor).toBe("grabbing");
    fireEvent.mouseUp(window);
    expect(document.body.style.cursor).toBe("crosshair");
    document.body.style.cursor = "";
  });

  test("a move drag adds the start ghost once; frames and camera turns only patch attributes", () => {
    const [yaw, setYaw] = createSignal(30);
    const g = gizmo({
      get yaw() {
        return yaw();
      },
      pitch: 20,
    });
    const svg = g.container.firstElementChild as SVGSVGElement;
    const seen: MutationRecord[] = [];
    const mo = new MutationObserver((list) => seen.push(...list));
    mo.observe(svg, { subtree: true, childList: true });
    fireEvent.mouseDown(g.handle("x"), { button: 0, clientX: 0, clientY: 0 });
    for (let i = 1; i <= 60; i++) fireEvent.mouseMove(window, { clientX: i * 2, clientY: i });
    mo.takeRecords().forEach((r) => seen.push(r));
    const added = seen.flatMap((r) => Array.from(r.addedNodes));
    expect(added.filter((n) => n.nodeType === 1)).toHaveLength(1);
    expect(svg.querySelector("[data-gizmo-ghost]")).not.toBeNull();
    fireEvent.mouseUp(window);
    expect(svg.querySelector("[data-gizmo-ghost]")).toBeNull();
    mo.takeRecords();
    seen.length = 0;
    // Small turns that keep the axes' depth order mount nothing.
    for (let i = 0; i < 40; i++) setYaw(30 + i * 0.25);
    mo.takeRecords().forEach((r) => seen.push(r));
    mo.disconnect();
    expect(seen).toHaveLength(0);
  });

  test("rotate rings rebuild their paths only when the camera moves", () => {
    const [yaw, setYaw] = createSignal(30);
    const g = gizmo({
      mode: "rotate",
      get yaw() {
        return yaw();
      },
      pitch: 20,
    });
    const ring = g.handle("x").querySelector("path:last-child") as SVGPathElement;
    const d0 = ring.getAttribute("d");
    // 73 points, one M or L each, split across front stretches.
    expect((d0?.match(/[ML]/g) ?? []).length).toBeLessThanOrEqual(73);
    fireEvent.mouseDown(g.handle("view"), { button: 0, clientX: 100, clientY: 0 });
    fireEvent.mouseMove(window, { clientX: 0, clientY: 100 });
    expect(ring.getAttribute("d")).toBe(d0);
    expect(g.container.querySelector("[data-gizmo-wedge]")).not.toBeNull();
    fireEvent.mouseUp(window);
    expect(g.container.querySelector("[data-gizmo-wedge]")).toBeNull();
    setYaw(60);
    expect(ring.getAttribute("d")).not.toBe(d0);
  });
});
