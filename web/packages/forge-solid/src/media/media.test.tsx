// The media clock's simulation, the controls' keys and ARIA, and the players' wiring: jsdom.
// Real elements, layout and drags are in media.browser.test.tsx.

import { fireEvent, render } from "@solidjs/testing-library";
import { createRoot, createSignal } from "solid-js";
import { afterEach, describe, expect, type FakeTimersConfig, test, vi } from "vitest";
import { AudioPlayer } from "./AudioPlayer.tsx";
import { PlayButton } from "./PlayButton.tsx";
import { Scrubber } from "./Scrubber.tsx";
import { fmtTime, type MediaApi, type MediaClock, useMedia } from "./useMedia.ts";
import { VideoPlayer } from "./VideoPlayer.tsx";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
  vi.useRealTimers();
});

const FAKE: FakeTimersConfig = {
  toFake: ["requestAnimationFrame", "cancelAnimationFrame", "performance", "setInterval", "clearInterval"],
};

describe("fmtTime", () => {
  test("m:ss under an hour, h:mm:ss from one; junk is 0:00", () => {
    expect(fmtTime(0)).toBe("0:00");
    expect(fmtTime(65.9)).toBe("1:05");
    expect(fmtTime(3600 + 61)).toBe("1:01:01");
    expect(fmtTime(-3)).toBe("0:00");
    expect(fmtTime(Number.NaN)).toBe("0:00");
    expect(fmtTime(Number.POSITIVE_INFINITY)).toBe("0:00");
  });
});

function clock(duration: number, loop = false): { m: MediaClock; api: MediaApi } {
  return createRoot((dispose) => {
    cleanup = dispose;
    const [, m, api] = useMedia({ duration, loop });
    return { m, api };
  });
}

describe("useMedia without src", () => {
  test("plays the simulated clip to its end; toggling after the end replays from 0", () => {
    vi.useFakeTimers(FAKE);
    const { m, api } = clock(2);
    expect(m.state).toBe("paused");
    expect(m.buffered).toBeCloseTo(0.3);
    api.toggle();
    expect(m.state).toBe("playing");
    vi.advanceTimersByTime(1000);
    expect(m.time).toBeGreaterThan(0.9);
    expect(m.time).toBeLessThan(1.1);
    vi.advanceTimersByTime(1500);
    expect(m.state).toBe("ended");
    expect(m.time).toBe(2);
    api.toggle();
    expect(m.state).toBe("playing");
    expect(m.time).toBe(0);
  });

  test("a playhead faster than the download stalls at its edge (loading) and goes on as it fills", () => {
    vi.useFakeTimers(FAKE);
    const { m, api } = clock(100);
    api.setRate(8);
    api.toggle();
    vi.advanceTimersByTime(4000);
    // From here the playhead rides the download's edge: it waits there each time it catches up.
    let stalled = 0;
    for (let frame = 0; frame < 30; frame++) {
      vi.advanceTimersByTime(16);
      expect(m.time).toBeLessThanOrEqual(m.buffered);
      if (m.state === "loading") {
        stalled++;
        expect(m.time).toBe(m.buffered);
      }
    }
    expect(stalled).toBeGreaterThan(10);
    api.setRate(1);
    vi.advanceTimersByTime(500);
    expect(m.state).toBe("playing");
  });

  test("seek clamps to the clip and buffers up to the playhead; a looping clip starts again", () => {
    vi.useFakeTimers(FAKE);
    const { m, api } = clock(10, true);
    api.seek(50);
    expect(m.time).toBe(10);
    expect(m.buffered).toBe(10);
    api.seek(9.5);
    api.toggle();
    vi.advanceTimersByTime(1000);
    expect(m.state).toBe("playing");
    expect(m.time).toBeLessThan(1);
  });

  test("the download interval stops once the clip is buffered", () => {
    vi.useFakeTimers(FAKE);
    const { m } = clock(1);
    expect(vi.getTimerCount()).toBe(1);
    vi.advanceTimersByTime(400);
    expect(m.buffered).toBe(1);
    expect(vi.getTimerCount()).toBe(0);
  });

  test("mute and volume: unmuting a silent clip restores half volume", () => {
    const { m, api } = clock(5);
    api.setVolume(0);
    expect(m.muted).toBe(true);
    api.toggleMute();
    expect(m.muted).toBe(false);
    expect(m.volume).toBe(0.5);
  });
});

describe("Scrubber", () => {
  test("a slider: ARIA values, ←/→ step (⇧ ×6), Home/End, clamped", () => {
    const seek = vi.fn();
    const [v, setV] = createSignal(20);
    const result = render(() => (
      <Scrubber
        value={v()}
        max={60}
        onSeek={(x) => {
          seek(x);
          setV(x);
        }}
      />
    ));
    cleanup = result.unmount;
    const s = result.getByRole("slider", { name: "Seek" });
    expect(s).toHaveAttribute("aria-valuenow", "20");
    expect(s).toHaveAttribute("aria-valuemax", "60");
    expect(s).toHaveAttribute("aria-valuetext", "0:20");
    expect(s.tabIndex).toBe(0);
    fireEvent.keyDown(s, { key: "ArrowRight" });
    expect(v()).toBe(25);
    fireEvent.keyDown(s, { key: "ArrowLeft", shiftKey: true });
    expect(v()).toBe(0);
    fireEvent.keyDown(s, { key: "End" });
    expect(v()).toBe(60);
    fireEvent.keyDown(s, { key: "ArrowRight" });
    expect(v()).toBe(60);
    fireEvent.keyDown(s, { key: "Home" });
    expect(v()).toBe(0);
    fireEvent.keyDown(s, { key: "a" });
    expect(seek).toHaveBeenCalledTimes(5);
  });

  test("short clips step by a fiftieth; a disabled scrubber has no knob, no tab stop and no keys", () => {
    const seek = vi.fn();
    const [disabled, setDisabled] = createSignal(false);
    const result = render(() => <Scrubber value={1} max={10} onSeek={seek} disabled={disabled()} />);
    cleanup = result.unmount;
    const s = result.getByRole("slider");
    fireEvent.keyDown(s, { key: "ArrowRight" });
    expect(seek).toHaveBeenLastCalledWith(1.2);
    expect(result.container.querySelector("[data-scrub-knob]")).not.toBeNull();
    setDisabled(true);
    expect(s.tabIndex).toBe(-1);
    expect(s).toHaveAttribute("aria-disabled", "true");
    expect(result.container.querySelector("[data-scrub-knob]")).toBeNull();
    fireEvent.keyDown(s, { key: "ArrowRight" });
    fireEvent.mouseDown(s);
    expect(seek).toHaveBeenCalledTimes(1);
  });
});

describe("PlayButton", () => {
  test("title and latch follow the state; an error is a dead key out of the tab order", () => {
    const click = vi.fn();
    const [state, setState] = createSignal<"paused" | "playing" | "loading" | "ended" | "error">("paused");
    const result = render(() => <PlayButton state={state()} onClick={click} progress={0.5} />);
    cleanup = result.unmount;
    const key = () => result.container.firstElementChild as HTMLElement;
    expect(key().title).toBe("Play");
    expect(key()).toHaveAttribute("role", "button");
    expect(key()).not.toHaveAttribute("aria-pressed");
    expect(result.container.querySelector("[data-play-progress]")).not.toBeNull();
    setState("playing");
    expect(key().title).toBe("Pause");
    expect(key()).toHaveAttribute("aria-pressed", "true");
    setState("loading");
    expect(key().title).toBe("Pause");
    setState("ended");
    expect(key().title).toBe("Replay");
    expect(key().querySelector(".ph-arrow-counter-clockwise")).not.toBeNull();
    fireEvent.click(key());
    expect(click).toHaveBeenCalledTimes(1);
    setState("error");
    expect(key().title).toBe("Can’t play");
    expect(key()).not.toHaveAttribute("role");
    expect(key().tabIndex).toBe(-1);
    expect(result.container.querySelector("[data-play-progress]")).toBeNull();
    fireEvent.click(key());
    expect(click).toHaveBeenCalledTimes(1);
  });
});

describe("AudioPlayer", () => {
  test("plays its simulated clip: time, title and volume", () => {
    vi.useFakeTimers(FAKE);
    const result = render(() => <AudioPlayer duration={90} title="Theme" meta="OGG" />);
    cleanup = result.unmount;
    result.getByText("Theme");
    result.getByText(/· OGG/);
    result.getByText("/ 1:30", { exact: false });
    fireEvent.click(result.getByTitle("Play"));
    vi.advanceTimersByTime(2100);
    result.getByText("0:02");
    fireEvent.click(result.getByTitle("Mute"));
    expect(result.getByRole("slider", { name: "Volume" })).toHaveAttribute("aria-valuetext", "0%");
    result.getByTitle("Unmute");
  });

  test("compact drops the title line; volume={false} drops the volume", () => {
    const result = render(() => <AudioPlayer duration={10} title="Theme" compact volume={false} />);
    cleanup = result.unmount;
    expect(result.queryByText("Theme")).toBeNull();
    expect(result.getAllByRole("slider")).toHaveLength(1);
  });
});

describe("VideoPlayer", () => {
  test("player keys: K toggles, ←/→ seek 5 s, M mutes; the speed key cycles", () => {
    vi.useFakeTimers(FAKE);
    const result = render(() => <VideoPlayer duration={60} title="Clip" />);
    cleanup = result.unmount;
    const box = result.container.firstElementChild as HTMLElement;
    const time = () => (result.container.querySelector("[data-video-time]") as HTMLElement).firstChild?.textContent;
    fireEvent.keyDown(box, { key: "ArrowRight" });
    expect(time()).toBe("0:05");
    fireEvent.keyDown(box, { key: "ArrowLeft" });
    expect(time()).toBe("0:00");
    fireEvent.keyDown(box, { key: "K" });
    result.getByTitle("Pause");
    fireEvent.keyDown(box, { key: "k" });
    result.getByTitle("Play");
    fireEvent.keyDown(box, { key: "m" });
    result.getByTitle("Unmute (M)");
    fireEvent.click(result.getByText("1×"));
    result.getByText("1.5×");
    fireEvent.click(result.getByText("1.5×"));
    fireEvent.click(result.getByText("2×"));
    result.getByText("0.5×");
  });

  test("a key a control inside took is not the player's too (deviation)", () => {
    vi.useFakeTimers(FAKE);
    const warn = vi.spyOn(console, "warn");
    const result = render(() => <VideoPlayer duration={60} />);
    cleanup = result.unmount;
    const time = () => (result.container.querySelector("[data-video-time]") as HTMLElement).firstChild?.textContent;
    // Space on the focused play key: the key presses on keydown and clicks on keyup: one toggle.
    const play = result.getByTitle("Play");
    fireEvent.keyDown(play, { key: " " });
    fireEvent.keyUp(play, { key: " " });
    result.getByTitle("Pause");
    fireEvent.keyDown(result.getByTitle("Pause"), { key: " " });
    fireEvent.keyUp(result.getByTitle("Pause"), { key: " " });
    result.getByTitle("Play");
    // → on the focused seek bar seeks once.
    fireEvent.keyDown(result.getByRole("slider", { name: "Seek" }), { key: "ArrowRight" });
    expect(time()).toBe("0:05");
    // M on the volume bar is still the player's.
    fireEvent.keyDown(result.getByRole("slider", { name: "Volume" }), { key: "m" });
    result.getByTitle("Unmute (M)");
    // No handler built a computation outside the tree (a memo per keypress).
    expect(warn).not.toHaveBeenCalled();
    warn.mockRestore();
  });

  test("clicking the frame toggles; the placeholder shows the time", () => {
    vi.useFakeTimers(FAKE);
    const result = render(() => <VideoPlayer duration={60} />);
    cleanup = result.unmount;
    const frame = result.container.querySelector("[data-video-frame]") as HTMLElement;
    fireEvent.click(frame);
    result.getByTitle("Pause");
    vi.advanceTimersByTime(1100);
    expect(frame.textContent).toBe("0:01");
  });
});
