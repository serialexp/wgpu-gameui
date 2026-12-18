import { ViewportStats, type ViewportStatsRow } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["viewport/ViewportStats"];

const STATIC: ViewportStatsRow[] = [
  { label: "frame", value: "16.4 ms" },
  { label: "draws", value: 1204 },
  { label: "tris", value: 96512, budget: 80000 },
  { label: "vram", value: "3.1 GB", warn: true },
  { label: "selected", value: "Crate_Stack" },
];

export default function ViewportStatsStory() {
  // A fresh rows array per frame, as a renderer would hand it: the rows patch in place.
  const [t, setT] = createSignal(0);
  let id = requestAnimationFrame(function tick(now) {
    setT(now);
    id = requestAnimationFrame(tick);
  });
  onCleanup(() => cancelAnimationFrame(id));
  const live = (): ViewportStatsRow[] => {
    const wave = Math.sin(t() / 900);
    return [
      { label: "frame", value: `${(4.2 + wave * 0.6).toFixed(1)} ms` },
      { label: "draws", value: Math.round(1100 + wave * 200) },
      { label: "tris", value: Math.round(78000 + wave * 6000), budget: 80000 },
    ];
  };
  return (
    <Row caption="Over budget or flagged rows turn amber · a live panel fed a new array every frame" align="start">
      <ViewportStats rows={STATIC} />
      <ViewportStats title="Live" rows={live()} />
    </Row>
  );
}
