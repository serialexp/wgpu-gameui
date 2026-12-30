// Timeline in jsdom: timecode, the transport keys, key selection and moves, adding and deleting keys,
// the keyboard's way to single keys, markers, and the row window's count. jsdom has no layout, so the
// rows window assumes a 600px view, every lane starts at x = 0, and nothing is painted; what the
// lanes' canvas draws is tested in Timeline.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { NO_LAYOUT_VIEW, OVERSCAN } from "../foundation/virtual.ts";
import { Timeline, type TimelineMarker, type TimelineTrack, timecode } from "./Timeline.tsx";

const k = (...ts: number[]) => ts.map((t) => ({ t }));
const TRACKS = (): TimelineTrack[] => [
  { id: "g", label: "Group", group: true },
  { id: "g.a", label: "A", depth: 1, keys: k(0, 10, 20) },
  { id: "g.b", label: "B", depth: 1, keys: k(10, 30) },
  { id: "lock", label: "Locked", locked: true, keys: k(5) },
];

function setup(tracks = TRACKS(), extra: { markers?: TimelineMarker[] } = {}) {
  const [tr, setTr] = createSignal(tracks);
  const [ms, setMs] = createSignal(extra.markers ?? []);
  const onChange = vi.fn((t: TimelineTrack[]) => setTr(t));
  const onMarkers = vi.fn((m: TimelineMarker[]) => setMs(m));
  const onFrame = vi.fn();
  const r = render(() => (
    <Timeline tracks={tr()} onChange={onChange} length={100} fps={24} markers={ms()} onMarkers={onMarkers} onFrame={onFrame} height={300} />
  ));
  const box = r.getByRole("application");
  const row = (id: string) => r.container.querySelector(`[data-track="${id}"]`) as HTMLElement;
  const lane = (id: string) => row(id).querySelector("[data-tl-lane]") as HTMLElement;
  /** Presses the key of `id` at frame `t`, drags it by `frames` and lets go. */
  const press = (id: string, t: number, frames = 0, init: MouseEventInit = {}) => {
    const x = xOf(t);
    fireEvent.mouseDown(lane(id), { button: 0, clientX: x, ...init });
    if (frames) fireEvent.mouseMove(window, { clientX: x + 6 * frames });
    fireEvent.mouseUp(window);
  };
  const key = (key: string, init: KeyboardEventInit = {}) => fireEvent.keyDown(box, { key, ...init });
  const said = () => r.container.querySelector("[aria-live]")?.textContent;
  const frames = (i: number) => tr()[i].keys?.map((x) => x.t);
  return { r, box, row, lane, press, key, said, frames, tracks: tr, markers: ms, onChange, onMarkers, onFrame };
}
/** The centre of frame `t` at the default zoom, 6 px a frame. */
const xOf = (t: number) => 10 + (t + 0.5) * 6;

describe("Timeline", () => {
  test("timecode is mm:ss:ff", () => {
    expect(timecode(0, 24)).toBe("00:00:00");
    expect(timecode(25, 24)).toBe("00:01:01");
    expect(timecode(24 * 61 + 3, 24)).toBe("01:01:03");
  });

  test("arrows, Home/End and , . step the playhead between frames and keys", () => {
    const { box, onFrame } = setup();
    fireEvent.keyDown(box, { key: "ArrowRight" });
    expect(onFrame).toHaveBeenLastCalledWith(1);
    fireEvent.keyDown(box, { key: "ArrowRight", shiftKey: true });
    expect(onFrame).toHaveBeenLastCalledWith(11);
    fireEvent.keyDown(box, { key: "." });
    expect(onFrame).toHaveBeenLastCalledWith(20);
    fireEvent.keyDown(box, { key: "," });
    expect(onFrame).toHaveBeenLastCalledWith(10);
    fireEvent.keyDown(box, { key: "," });
    expect(onFrame).toHaveBeenLastCalledWith(5);
    fireEvent.keyDown(box, { key: "End" });
    expect(onFrame).toHaveBeenLastCalledWith(100);
    fireEvent.keyDown(box, { key: "." });
    expect(onFrame).toHaveBeenLastCalledWith(100);
    fireEvent.keyDown(box, { key: "Home" });
    expect(onFrame).toHaveBeenLastCalledWith(0);
    fireEvent.keyDown(box, { key: "ArrowLeft" });
    expect(onFrame).toHaveBeenLastCalledWith(0);
  });

  test("a group's key selects its children's keys at that frame", () => {
    const { r, press } = setup();
    press("g", 10);
    expect(r.getByText("2 keys")).toBeTruthy();
    press("g", 20);
    expect(r.getByText("1 key")).toBeTruthy();
  });

  test("Shift adds a key to the selection and takes it off again; a press on the lane clears it", () => {
    const { r, press } = setup();
    press("g.a", 0);
    press("g.b", 30, 0, { shiftKey: true });
    expect(r.getByText("2 keys")).toBeTruthy();
    press("g.a", 0, 0, { shiftKey: true });
    expect(r.getByText("1 key")).toBeTruthy();
    press("g.a", 15);
    expect(r.queryByText(/^\d+ keys?$/)).toBeNull();
  });

  test("dragging selected keys moves them by whole frames; locked tracks never move", () => {
    const { press, frames, key } = setup();
    press("g.a", 10, 3);
    expect(frames(1)).toEqual([0, 13, 20]);
    // Ctrl+A then a drag: the locked key stays.
    key("a", { ctrlKey: true });
    press("g.a", 0, 2);
    expect(frames(1)).toEqual([2, 15, 22]);
    expect(frames(2)).toEqual([12, 32]);
    expect(frames(3)).toEqual([5]);
  });

  test("a drag stops at frame 0 and at the last frame", () => {
    const { press, frames } = setup();
    press("g.b", 30, 500);
    expect(frames(2)).toEqual([10, 100]);
    press("g.b", 10, -500);
    expect(frames(2)).toEqual([0, 100]);
  });

  test("Delete removes the selected keys; double-click on a lane adds one", () => {
    const { press, key, lane, frames, said } = setup();
    press("g.a", 20);
    key("Delete");
    expect(frames(1)).toEqual([0, 10]);
    expect(said()).toBe("1 key deleted");
    fireEvent.dblClick(lane("g.b"), { clientX: xOf(0) });
    expect(frames(2)).toEqual([0, 10, 30]);
  });

  test("the pointer over a key shows its title and the move cursor, except on a locked track", () => {
    const { lane } = setup([
      { id: "a", label: "A", keys: [{ t: 4, interp: "hold" }] },
      { id: "lock", label: "Locked", locked: true, keys: k(5) },
    ]);
    fireEvent.mouseMove(lane("a"), { clientX: xOf(4) });
    expect(lane("a").title).toBe("A · 4 · hold");
    expect(lane("a").style.cursor).toBe("ew-resize");
    fireEvent.mouseMove(lane("a"), { clientX: xOf(8) });
    expect(lane("a").title).toBe("");
    expect(lane("a").style.cursor).toBe("");
    fireEvent.mouseMove(lane("lock"), { clientX: xOf(5) });
    expect(lane("lock").title).toBe("Locked · 5");
    expect(lane("lock").style.cursor).toBe("");
  });

  test("an edit keeps the elements of every row", () => {
    const { press, row } = setup();
    const before = ["g", "g.a", "g.b", "lock"].map(row);
    press("g.a", 10, 2);
    expect(["g", "g.a", "g.b", "lock"].map(row)).toEqual(before);
  });

  describe("from the keyboard", () => {
    test("↑ ↓ choose a track and say what it holds; , and . then step through that track only", () => {
      const { key, said, onFrame, r } = setup();
      expect(r.container.querySelector("[data-tl-cell]")).toBeNull();
      key("ArrowDown");
      expect(said()).toBe("Group, group, open, track 1 of 4, 4 keys, Frame 0, key");
      expect(r.container.querySelector("[data-tl-cell]")).toBeTruthy();
      key("ArrowDown");
      key("ArrowDown");
      expect(said()).toBe("B, track 3 of 4, 2 keys, Frame 0, no key");
      key(".");
      expect(onFrame).toHaveBeenLastCalledWith(10);
      expect(said()).toBe("Frame 10, ease key");
      key(".");
      expect(onFrame).toHaveBeenLastCalledWith(30);
      key("ArrowDown");
      key("ArrowDown");
      expect(said()).toBe("Locked, locked, track 4 of 4, 1 key, Frame 30, no key");
    });

    test("↑ ↓ start from the track last pressed", () => {
      const { key, press, said } = setup();
      press("g.b", 10);
      key("ArrowUp");
      expect(said()).toMatch(/^B, /);
    });

    test("Enter selects the key at the playhead, Shift+Enter adds one, Alt+arrows move them", () => {
      const { key, frames, said, onFrame, r } = setup();
      key("ArrowDown");
      key("ArrowDown");
      key(".");
      key("Enter");
      expect(said()).toBe("Frame 10, ease key, selected");
      key("ArrowDown");
      key("Enter", { shiftKey: true });
      expect(r.getByText("2 keys")).toBeTruthy();
      key("ArrowRight", { altKey: true });
      expect(frames(1)).toEqual([0, 11, 20]);
      expect(frames(2)).toEqual([11, 30]);
      expect(said()).toBe("2 keys moved on 1 frame");
      // The playhead went along, so the same keys move again.
      expect(onFrame).toHaveBeenLastCalledWith(11);
      key("ArrowLeft", { altKey: true, shiftKey: true });
      expect(frames(2)).toEqual([1, 30]);
      expect(said()).toBe("2 keys moved back 10 frames");
      // Frame 0 stops them.
      key("ArrowLeft", { altKey: true, shiftKey: true });
      expect(frames(2)).toEqual([0, 30]);
    });

    test("K adds a key at the playhead; not to a group or a locked track", () => {
      const { key, frames, said } = setup();
      key("ArrowRight", { shiftKey: true });
      key("ArrowRight");
      key("k");
      expect(frames(1)).toEqual([0, 10, 20]);
      key("ArrowDown");
      key("k");
      key("ArrowDown");
      key("k");
      expect(frames(1)).toEqual([0, 10, 11, 20]);
      expect(said()).toBe("Frame 11, ease key, selected");
      key("ArrowDown");
      key("ArrowDown");
      key("k");
      expect(frames(2)).toEqual([10, 30]);
      expect(frames(3)).toEqual([5]);
    });

    test("Alt+↑ closes the group and Alt+↓ opens it", () => {
      const { key, row, said } = setup();
      key("ArrowDown");
      key("ArrowUp", { altKey: true });
      expect(row("g.a")).toBeNull();
      expect(said()).toMatch(/^Group, group, closed, track 1 of 2/);
      key("ArrowDown", { altKey: true });
      expect(row("g.a")).toBeTruthy();
    });

    test("Escape clears the selection, then the track", () => {
      const { key, r } = setup();
      key("ArrowDown");
      key("Enter");
      key("Escape");
      expect(r.queryByText(/^\d+ keys?$/)).toBeNull();
      expect(r.container.querySelector("[data-tl-cell]")).toBeTruthy();
      key("Escape");
      expect(r.container.querySelector("[data-tl-cell]")).toBeNull();
    });

    test("the chosen track's M and L take their own keys: Space on one doesn't start playback", () => {
      const { key, r, tracks } = setup();
      key("ArrowDown");
      key("ArrowDown");
      const mute = r.getByTitle("Mute track");
      fireEvent.keyDown(mute, { key: " " });
      fireEvent.keyUp(mute, { key: " " });
      expect(tracks()[1].muted).toBe(true);
      expect(r.getByTitle("Play · Space")).toBeTruthy();
    });
  });

  test("mute and lock flags patch the track", () => {
    const { r, tracks, row } = setup();
    fireEvent.mouseEnter(row("g.a"));
    fireEvent.click(r.getByTitle("Mute track"));
    expect(tracks()[1].muted).toBe(true);
    fireEvent.click(r.getByTitle("Unlock track"));
    expect(tracks()[3].locked).toBe(false);
  });

  test("M adds a named marker at the playhead; Delete removes the selected one", () => {
    const { box, markers, r } = setup();
    fireEvent.keyDown(box, { key: "ArrowRight", shiftKey: true });
    fireEvent.keyDown(box, { key: "m" });
    expect(markers()).toEqual([{ t: 10, label: "Marker 1" }]);
    const input = r.container.querySelector("[data-tl-marker] input") as HTMLInputElement;
    fireEvent.input(input, { target: { value: "cut" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(markers()).toEqual([{ t: 10, label: "cut" }]);
    fireEvent.mouseDown(r.getByText("cut"), { button: 0 });
    fireEvent.mouseUp(window);
    fireEvent.keyDown(box, { key: "Delete" });
    expect(markers()).toEqual([]);
  });

  test("collapsing a group hides its rows", () => {
    const { row } = setup();
    const toggle = [...row("g").querySelectorAll("span")].find((s) => s.textContent === "▾") as HTMLElement;
    fireEvent.click(toggle);
    expect(row("g.a")).toBeNull();
    expect(row("lock")).toBeTruthy();
  });

  test("5000 tracks mount a window of rows", () => {
    const many = Array.from({ length: 5000 }, (_, i) => ({ id: `t${i}`, label: `T${i}`, keys: k(i % 100) }));
    const { r } = setup(many);
    const mounted = r.container.querySelectorAll("[data-vrow]").length;
    expect(mounted).toBeGreaterThan(5);
    expect(mounted).toBeLessThanOrEqual(Math.ceil((NO_LAYOUT_VIEW + OVERSCAN) / 20) + 1);
  });
});
