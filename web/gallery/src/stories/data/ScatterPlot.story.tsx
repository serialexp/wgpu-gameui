import { ScatterPlot, type ScatterPoint } from "@aeolun/forge-solid";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/ScatterPlot"];

const DAY = 864e5;
const NOW = new Date(2026, 11, 18).getTime();
const READINGS: ScatterPoint[] = Array.from({ length: 42 }, (_, i) => {
  const y = 38 + ((i * 7919) % 23) + (i % 9 === 4 ? 45 : 0);
  return {
    x: NOW - (41 - i) * (DAY / 3),
    y,
    flagged: i % 9 === 4,
    tip: new Date(NOW - (41 - i) * (DAY / 3)).toLocaleString("en", { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" }),
  };
});

const N = 10_000;
/** A stable pseudo-random 0..1 per (i, salt). */
const hash = (i: number, salt: number) => {
  const s = Math.sin(i * 127.1 + salt * 311.7) * 43758.5453;
  return s - Math.floor(s);
};
const MANY: ScatterPoint[] = Array.from({ length: N }, (_, i) => {
  const x = hash(i, 1);
  // Roughly normal spread (sum of three uniforms) around a rising trend; a few outliers flagged.
  const noise = (hash(i, 2) + hash(i, 3) + hash(i, 4) - 1.5) * 16;
  const flagged = hash(i, 5) < 0.004;
  return { x, y: Math.max(0, 30 + x * 40 + noise + (flagged ? 45 : 0)), flagged };
});

export default function ScatterPlotStory() {
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <div class="story-block" style={{ width: "320px" }}>
        <Caption>time x · median · flagged points excluded from fit</Caption>
        <ScatterPlot points={READINGS} referenceY={48} format={(v) => `${v} ms`} xLabels={["14 d ago", "now"]} />
      </div>
      <div class="story-block" style={{ width: "320px" }}>
        <Caption>10 000 points, painted into one canvas</Caption>
        <ScatterPlot points={MANY} format={(v) => v.toFixed(1)} height={140} />
      </div>
      <div class="story-block" style={{ width: "240px" }}>
        <Caption>not enough readings</Caption>
        <ScatterPlot points={READINGS.slice(0, 2)} />
      </div>
    </div>
  );
}
