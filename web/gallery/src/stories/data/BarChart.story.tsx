import { type Bar, BarChart, type BarSeries } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/BarChart"];

const DAYS = ["Dec 1", "Dec 2", "Dec 3", "Dec 4", "Dec 5", "Dec 6", "Dec 7", "Dec 8", "Dec 9", "Dec 10", "Dec 11", "Dec 12", "Dec 13", "Dec 14"];
const SERIES: BarSeries[] = [
  { name: "Input", colour: "oklch(0.68 0.1 200)" },
  { name: "Output", colour: "oklch(0.72 0.11 140)" },
  { name: "Cache (est.)", colour: "oklch(0.74 0.1 70)", estimated: true },
];
const M = (v: number) => (v >= 1e6 ? `${(v / 1e6).toFixed(1)}M` : v >= 1e3 ? `${Math.round(v / 1e3)}k` : String(Math.round(v)));

const USAGE: Bar[] = DAYS.map((label, i) => ({
  label,
  long_label: `Sunday, ${label}`.replace("Sunday", ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][i % 7]),
  segments: [180e3 + ((i * 73e3) % 300e3), 60e3 + ((i * 31e3) % 90e3), i % 3 ? 40e3 : 0],
  reference: 520e3,
  current: i === DAYS.length - 1,
}));
const SHARE = USAGE.map((_, i) => (i === 4 ? null : 0.2 + ((i * 17) % 60) / 100));

const OUTLIER: Bar[] = DAYS.slice(0, 8).map((label, i) => ({ label, segments: [i === 5 ? 3.4e6 : 120e3 + i * 30e3, 40e3] }));

const N = 10_000;
const MANY: Bar[] = Array.from({ length: N }, (_, i) => ({
  label: `#${i}`,
  segments: [20 + Math.sin(i / 200) * 12 + ((i * 7919) % 9), 8 + ((i * 104_729) % 6)],
  current: i === N - 1,
}));

export default function BarChartStory() {
  return (
    <div class="story-block" style={{ width: "640px", gap: "18px" }}>
      <Caption>stacked · estimated series · reference cap · current window · overlay on a right axis</Caption>
      <BarChart
        bars={USAGE}
        series={SERIES}
        format={M}
        overlay={{ values: SHARE, max: 1, format: (v) => `${Math.round(v * 100)}%`, colour: "oklch(0.86 0.04 300)", label: "Cache hit" }}
      />
      <Caption>a lone outlier is clipped with a break</Caption>
      <BarChart bars={OUTLIER} series={SERIES.slice(0, 2)} format={M} height={120} />
      <Caption>10 000 bars, painted into one canvas</Caption>
      <BarChart bars={MANY} series={SERIES.slice(0, 2)} height={120} />
      <Caption>empty · all zero</Caption>
      <div class="story-row story-row-start" style={{ gap: "18px" }}>
        <div style={{ width: "300px" }}>
          <BarChart bars={[]} series={SERIES} height={70} legend={false} />
        </div>
        <div style={{ width: "300px" }}>
          <BarChart bars={DAYS.slice(0, 5).map((label) => ({ label, segments: [0] }))} series={SERIES} height={70} legend={false} />
        </div>
      </div>
    </div>
  );
}
