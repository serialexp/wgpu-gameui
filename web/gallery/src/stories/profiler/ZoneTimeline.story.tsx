import { FrameGraph, type ProfThread, type ProfView, type ProfZone, ZoneTimeline } from "@aeolun/forge-solid";
import { createMemo, createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { BUDGET, capture, FIRST, framePos } from "./capture.ts";

export const claims = ["profiler/ZoneTimeline"];

const mono = { "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-dim)" } as const;

export default function ZoneTimelineStory() {
  const cap = capture(240);
  const [view, setView] = createSignal<ProfView>({ start: cap.frames[161].start - 0.4, end: cap.frames[164].end + 0.4 });
  const [sel, setSel] = createSignal<ProfZone | null>(null);
  const [selT, setSelT] = createSignal<{ name: string } | null>(null);
  const range = createMemo((): [number, number] => [framePos(cap.frames, view().start), framePos(cap.frames, view().end)]);
  const onRange = ([a, b]: [number, number]) => setView({ start: cap.frames[a].start, end: cap.frames[b - 1].end });
  // A long capture: 2 000 frames × ~160 zones each.
  const long = capture(2000, 11);
  const zones = long.threads.reduce((a: number, t: ProfThread) => a + t.zones.length, 0);
  return (
    <div class="story-block" style={{ gap: "18px" }}>
      <Row caption="linked to a FrameGraph · wheel zoom · drag pan · shift-drag measure · dbl-click fit · click a frame # · click a lane header" align="start">
        <div style={{ width: "1000px", display: "flex", "flex-direction": "column", gap: "12px" }}>
          <FrameGraph frames={cap.durs} budget={BUDGET} firstId={FIRST} range={range()} onRangeChange={onRange} />
          <ZoneTimeline
            threads={cap.threads}
            frames={cap.frames}
            firstId={FIRST}
            budget={BUDGET}
            view={view()}
            onViewChange={setView}
            selected={sel()}
            onSelect={(z, t) => {
              setSel(z);
              setSelT(t);
            }}
          />
          <span style={mono}>selected: {sel() ? `${sel()?.name} · ${selT()?.name}` : "—"}</span>
        </div>
      </Row>
      <Row caption={`${zones.toLocaleString("en")} zones, whole capture in view · sub-pixel runs merge`} align="start">
        <div style={{ width: "1000px" }}>
          <ZoneTimeline threads={long.threads} frames={long.frames} budget={BUDGET} />
        </div>
      </Row>
    </div>
  );
}
