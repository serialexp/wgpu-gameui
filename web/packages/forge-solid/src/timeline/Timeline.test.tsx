// Timeline in jsdom: timecode, the transport keys, key selection and moves, adding and deleting keys,
// markers, and the row and key windows' counts. jsdom has no layout, so the rows window assumes a
// 600px view and the key window is off (every key of a mounted row mounts); the horizontal
// culling and decimation are in Timeline.browser.test.tsx.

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
  const key = (id: string, t: number) => row(id).querySelector(`[data-key="${t}"]`) as HTMLElement;
  return { r, box, row, key, tracks: tr, markers: ms, onChange, onMarkers, onFrame };
}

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

  test("a group summarises its children's keys; its key selects theirs", () => {
    const { r, row, key } = setup();
    expect([...row("g").querySelectorAll("[data-key]")].map((e) => e.getAttribute("data-key"))).toEqual(["0", "10", "20", "30"]);
    fireEvent.mouseDown(key("g", 10), { button: 0 });
    fireEvent.mouseUp(window);
    expect(r.getByText("2 keys")).toBeTruthy();
  });

  test("dragging selected keys moves them by whole frames; locked tracks never move", () => {
    const { key, tracks, box } = setup();
    fireEvent.mouseDown(key("g.a", 10), { button: 0, clientX: 100 });
    fireEvent.mouseMove(window, { clientX: 100 + 6 * 3 });
    fireEvent.mouseUp(window);
    expect(tracks()[1].keys?.map((x) => x.t)).toEqual([0, 13, 20]);
    // Ctrl+A then a drag: the locked key stays.
    fireEvent.keyDown(box, { key: "a", ctrlKey: true });
    fireEvent.mouseDown(key("g.a", 0), { button: 0, clientX: 0 });
    fireEvent.mouseMove(window, { clientX: 12 });
    fireEvent.mouseUp(window);
    expect(tracks()[1].keys?.map((x) => x.t)).toEqual([2, 15, 22]);
    expect(tracks()[2].keys?.map((x) => x.t)).toEqual([12, 32]);
    expect(tracks()[3].keys?.map((x) => x.t)).toEqual([5]);
  });

  test("a drag stops at frame 0 and at the last frame", () => {
    const { key, tracks } = setup();
    fireEvent.mouseDown(key("g.b", 30), { button: 0, clientX: 0 });
    fireEvent.mouseMove(window, { clientX: 6 * 500 });
    fireEvent.mouseUp(window);
    expect(tracks()[2].keys?.map((x) => x.t)).toEqual([10, 100]);
  });

  test("Delete removes the selected keys; double-click on a lane adds one", () => {
    const { key, row, tracks, box } = setup();
    fireEvent.mouseDown(key("g.a", 20), { button: 0 });
    fireEvent.mouseUp(window);
    fireEvent.keyDown(box, { key: "Delete" });
    expect(tracks()[1].keys?.map((x) => x.t)).toEqual([0, 10]);
    const lane = row("g.b").children[1] as HTMLElement;
    fireEvent.dblClick(lane, { clientX: 0 });
    expect(tracks()[2].keys?.map((x) => x.t)).toEqual([0, 10, 30]);
  });

  test("an edit keeps the elements of the rows it did not touch", () => {
    const { key, row } = setup();
    const b = row("g.b");
    const bKey = key("g.b", 10);
    fireEvent.mouseDown(key("g.a", 10), { button: 0, clientX: 0 });
    fireEvent.mouseMove(window, { clientX: 12 });
    fireEvent.mouseUp(window);
    expect(row("g.b")).toBe(b);
    expect(key("g.b", 10)).toBe(bKey);
  });

  test("a drop restyles the keys of the edited row only", () => {
    const many: TimelineTrack[] = Array.from({ length: 12 }, (_, i) => ({
      id: `t${i}`,
      label: `T${i}`,
      keys: k(...Array.from({ length: 20 }, (_, j) => j * 4)),
    }));
    const { key, r } = setup(many);
    expect(r.container.querySelectorAll("[data-key]").length).toBe(12 * 20);
    fireEvent.mouseDown(key("t0", 8), { button: 0, clientX: 0 });
    fireEvent.mouseMove(window, { clientX: 6 });
    const spy = vi.spyOn(CSSStyleDeclaration.prototype, "setProperty");
    fireEvent.mouseUp(window);
    const lefts = spy.mock.calls.filter(([p]) => p === "left").length;

    spy.mockRestore();
    // Each key sets `left` once when it restyles; untouched rows' 220 keys must not.
    expect(lefts).toBeGreaterThan(0);
    expect(lefts).toBeLessThanOrEqual(20 + 4);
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
