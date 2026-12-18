// The players on real media elements, and the scrubber's drag: Chromium. The clips are the
// gallery's (web/gallery/public/media/, six seconds each, made with ffmpeg).

import { fireEvent, render } from "@solidjs/testing-library";
import { afterEach, describe, expect, test, vi } from "vitest";
import { AudioPlayer } from "./AudioPlayer.tsx";
import { Scrubber } from "./Scrubber.tsx";
import { VideoPlayer } from "./VideoPlayer.tsx";

const CLIP = "/gallery/public/media/clip.webm";
const TONE = "/gallery/public/media/tone.ogg";

let cleanup: (() => void) | undefined;
afterEach(() => {
  cleanup?.();
  cleanup = undefined;
});

const until = (check: () => boolean) => vi.waitFor(() => expect(check()).toBe(true), { timeout: 5000, interval: 20 });

describe("VideoPlayer on a real <video>", () => {
  test("mirrors the element; a timeupdate repaints only the time, the seek bar and its ARIA", async () => {
    const result = render(() => (
      <div style={{ width: "480px" }}>
        <VideoPlayer src={CLIP} title="Test card" />
      </div>
    ));
    cleanup = result.unmount;
    const video = result.container.querySelector("video") as HTMLVideoElement;
    const time = result.container.querySelector("[data-video-time]") as HTMLElement;
    await until(() => time.textContent === "0:00 / 0:06");
    const seek = result.getByRole("slider", { name: "Seek" });
    const play = result.getByTitle("Play");
    const changed = new Set<Node>();
    const watch = new MutationObserver((records) => {
      for (const r of records) {
        changed.add(r.type === "characterData" ? (r.target.parentNode as Node) : r.target);
        for (const n of r.addedNodes) changed.add(n);
      }
    });
    watch.observe(result.container, { subtree: true, childList: true, attributes: true, characterData: true });
    video.currentTime = 3;
    await until(() => time.textContent === "0:03 / 0:06");
    watch.disconnect();
    expect(changed.has(time)).toBe(true);
    // What a new time touches: the time text, the seek slider's value, its fill and knob.
    const allowed = new Set<Node>([
      time,
      seek,
      seek.querySelector("[data-scrub-played]") as Node,
      seek.querySelector("[data-scrub-knob]") as Node,
      seek.querySelector("[data-scrub-buffered]") as Node,
    ]);
    const extra = [...changed].filter((n) => !allowed.has(n));
    expect(extra.map((n) => (n as Element).outerHTML ?? n.textContent)).toEqual([]);
    expect(seek).toHaveAttribute("aria-valuenow", "3");
    expect(result.getByTitle("Play")).toBe(play);
  });

  test("player keys drive the element: → seeks it, M mutes it, the speed key sets its rate", async () => {
    const result = render(() => (
      <div style={{ width: "480px" }}>
        <VideoPlayer src={CLIP} />
      </div>
    ));
    cleanup = result.unmount;
    const video = result.container.querySelector("video") as HTMLVideoElement;
    const box = result.container.firstElementChild?.firstElementChild as HTMLElement;
    await until(() => video.readyState >= 1);
    fireEvent.keyDown(box, { key: "ArrowRight" });
    expect(video.currentTime).toBe(5);
    fireEvent.keyDown(box, { key: "m" });
    expect(video.muted).toBe(true);
    await until(() => !!result.queryByTitle("Unmute (M)"));
    fireEvent.click(result.getByText("1×"));
    expect(video.playbackRate).toBe(1.5);
  });

  test("a src that fails shows the error and kills the controls", async () => {
    const result = render(() => <VideoPlayer src="/gallery/public/media/missing.webm" />);
    cleanup = result.unmount;
    await until(() => !!result.queryByText("Can’t play this video"));
    expect(result.getByTitle("Can’t play").tabIndex).toBe(-1);
    expect(result.getByRole("slider", { name: "Seek" }).tabIndex).toBe(-1);
  });
});

describe("AudioPlayer on a real <audio>", () => {
  test("reads the clip's length and seeks the element from the bar's keys", async () => {
    const result = render(() => (
      <div style={{ width: "420px" }}>
        <AudioPlayer src={TONE} title="Tone" meta="OGG" />
      </div>
    ));
    cleanup = result.unmount;
    const audio = result.container.querySelector("audio") as HTMLAudioElement;
    await until(() => !!result.queryByText("/ 0:06", { exact: false }));
    fireEvent.keyDown(result.getByRole("slider", { name: "Seek" }), { key: "End" });
    expect(audio.currentTime).toBeGreaterThan(5.9);
    fireEvent.keyDown(result.getByRole("slider", { name: "Volume" }), { key: "Home" });
    expect(audio.muted).toBe(true);
    expect(audio.volume).toBe(0);
  });
});

describe("Scrubber drag", () => {
  test("seeks live under the pointer, brackets the drag with onScrub, and shows the hover tip", () => {
    const seek = vi.fn();
    const scrub = vi.fn();
    const result = render(() => (
      <div style={{ width: "200px", padding: "30px 0 0" }}>
        <Scrubber value={0} max={100} onSeek={seek} onScrub={scrub} />
      </div>
    ));
    cleanup = result.unmount;
    const s = result.getByRole("slider");
    const track = s.firstElementChild as HTMLElement;
    const r = track.getBoundingClientRect();
    fireEvent.mouseMove(s, { clientX: r.left + r.width / 4, clientY: r.top });
    const tip = result.container.querySelector("[data-scrub-tip]") as HTMLElement;
    expect(tip.textContent).toBe("0:25");
    fireEvent.mouseDown(s, { clientX: r.left + r.width / 2, clientY: r.top });
    expect(scrub).toHaveBeenCalledWith(true);
    expect(seek).toHaveBeenLastCalledWith(50);
    fireEvent.mouseMove(window, { clientX: r.right + 40, clientY: r.top });
    expect(seek).toHaveBeenLastCalledWith(100);
    fireEvent.mouseUp(window);
    expect(scrub).toHaveBeenLastCalledWith(false);
    expect(scrub).toHaveBeenCalledTimes(2);
    fireEvent.mouseLeave(s);
    expect(result.container.querySelector("[data-scrub-tip]")).toBeNull();
  });
});
