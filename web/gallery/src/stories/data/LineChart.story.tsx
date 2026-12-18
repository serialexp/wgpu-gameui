import { LineChart, type LineSeries, LineSwatch } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/LineChart"];

const HOUR = 3600e3;
const T0 = new Date(2026, 11, 14, 0, 0).getTime();
const X = Array.from({ length: 96 }, (_, i) => T0 + i * HOUR);
const wave = (i: number, p: number, a: number, b: number) => Math.max(0, a + Math.sin(i / p) * b + ((i * 7919) % 11));
const SERIES: LineSeries[] = [
  { name: "Frame time", colour: "oklch(0.72 0.11 200)", values: X.map((_, i) => wave(i, 7, 40, 18)), area: true },
  { name: "GPU", colour: "oklch(0.74 0.11 70)", values: X.map((_, i) => (i > 40 && i < 46 ? null : wave(i, 11, 25, 10))) },
  { name: "Forecast", colour: "oklch(0.7 0.08 300)", values: X.map((_, i) => wave(i, 9, 55, 6)), estimated: true },
];

const N = 10_000;
const BIG: LineSeries[] = [
  {
    name: "Bodies awake",
    colour: "oklch(0.72 0.11 140)",
    values: Array.from({ length: N }, (_, i) => 400 + Math.sin(i / 300) * 250 + Math.sin(i / 13) * 40 + ((i * 7919) % 60)),
    area: true,
  },
];

export default function LineChartStory() {
  const [hot, setHot] = createSignal<number | null>(null);
  return (
    <div class="story-block" style={{ width: "640px", gap: "18px" }}>
      <Caption>{`time axis · gap · estimated · running point · limit · hovered ${hot() ?? "—"}`}</Caption>
      <LineChart
        x={X}
        series={SERIES}
        time
        current
        referenceY={80}
        referenceLabel="budget"
        format={(v) => `${Math.round(v)} ms`}
        hovered={hot()}
        onHover={setHot}
      />
      <Caption>10 000 points, reduced to a min and max per pixel column</Caption>
      <LineChart series={BIG} height={140} />
      <Caption>empty · all zero</Caption>
      <div class="story-row story-row-start" style={{ gap: "18px" }}>
        <div style={{ width: "300px" }}>
          <LineChart series={[{ name: "a", colour: "red", values: [] }]} height={80} legend={false} />
        </div>
        <div style={{ width: "300px" }}>
          <LineChart series={[{ name: "a", colour: "red", values: [0, 0, 0, 0] }]} height={80} legend={false} />
        </div>
      </div>
      <span class="story-row">
        <LineSwatch colour="oklch(0.72 0.11 200)" />
        <span class="story-caption">LineSwatch</span>
      </span>
    </div>
  );
}
