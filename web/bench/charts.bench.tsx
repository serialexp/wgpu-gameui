// The charts at 10 000 points: mount, hover, a data change, and BarChart's legend fade. The
// geometry is built once per data change and hover finds its point without a scan
// (docs/design/forge-web.md, "Performance").

import { createSignal } from "solid-js";
import { beforeAll, test } from "vitest";
import { BarChart } from "../packages/forge-solid/src/data/BarChart.tsx";
import { LineChart } from "../packages/forge-solid/src/data/LineChart.tsx";
import { ScatterPlot } from "../packages/forge-solid/src/data/ScatterPlot.tsx";
import { bars, barSeries, lineValues, SCALE as N, scatterPoints } from "../packages/forge-solid/src/scale.test-util.ts";
import { loadForge, type Mounted, measure, mount, mouse, settle } from "./harness.tsx";

beforeAll(loadForge);

/** Alternate between two points across `el`, so every sample moves the hover. */
function hoverer(el: Element, y: number) {
  let flip = false;
  return () => {
    const r = el.getBoundingClientRect();
    flip = !flip;
    mouse(el, "mousemove", r.left + r.width * (flip ? 0.3 : 0.7), r.top + y);
  };
}

test("LineChart", async ({ bench }) => {
  const a = lineValues(N);
  const b = lineValues(N, 300);
  const colour = "oklch(0.7 0.1 200)";
  let m: Mounted | undefined;
  await measure(bench, "linechart.10k.mount.frame", () => {
    m = mount(() => (
      <div style={{ width: "600px" }}>
        <LineChart series={[{ name: "load", colour, values: a, area: true }]} />
      </div>
    ));
  }, { afterEach: () => m?.dispose() });

  const [values, setValues] = createSignal(a);
  m = mount(() => (
    <div style={{ width: "600px" }}>
      <LineChart series={[{ name: "load", colour, values: values(), area: true }]} />
    </div>
  ));
  await settle();
  await measure(bench, "linechart.10k.hover.frame", hoverer(m.el.querySelector("[data-chart-hit]") as Element, 40));
  let flip = false;
  await measure(bench, "linechart.10k.data.frame", () => {
    flip = !flip;
    setValues(flip ? b : a);
  });
  m.dispose();
});

test("BarChart", async ({ bench }) => {
  const a = bars(N);
  const b = bars(N, 3);
  let m: Mounted | undefined;
  await measure(bench, "barchart.10k.mount.frame", () => {
    m = mount(() => (
      <div style={{ width: "900px" }}>
        <BarChart bars={a} series={barSeries} />
      </div>
    ));
  }, { afterEach: () => m?.dispose() });

  const [data, setData] = createSignal(a);
  m = mount(() => (
    <div style={{ width: "900px" }}>
      <BarChart bars={data()} series={barSeries} />
    </div>
  ));
  await settle();
  await measure(bench, "barchart.10k.hover.frame", hoverer(m.el.querySelector("[data-chart-hit]") as Element, 50));
  const hit = m.el.querySelector("[data-chart-hit]") as Element;
  hit.dispatchEvent(new MouseEvent("mouseleave", { bubbles: false }));
  await settle();
  // Hovering a legend entry fades the other series: every bar repaints.
  const entry = [...m.el.querySelectorAll<HTMLElement>("span")].find((s) => s.textContent === "in") as HTMLElement;
  let flip = false;
  await measure(bench, "barchart.10k.legendfade.frame", () => {
    flip = !flip;
    entry.dispatchEvent(new MouseEvent(flip ? "mouseenter" : "mouseleave"));
  });
  entry.dispatchEvent(new MouseEvent("mouseleave"));
  await settle();
  await measure(bench, "barchart.10k.data.frame", () => {
    flip = !flip;
    setData(flip ? b : a);
  });
  m.dispose();
});

test("ScatterPlot", async ({ bench }) => {
  const a = scatterPoints(N);
  const b = scatterPoints(N, 11);
  let m: Mounted | undefined;
  await measure(bench, "scatterplot.10k.mount.frame", () => {
    m = mount(() => (
      <div style={{ width: "400px" }}>
        <ScatterPlot points={a} />
      </div>
    ));
  }, { afterEach: () => m?.dispose() });

  const [points, setPoints] = createSignal(a);
  m = mount(() => (
    <div style={{ width: "400px" }}>
      <ScatterPlot points={points()} />
    </div>
  ));
  await settle();
  const well = (m.el.querySelector("canvas") as HTMLCanvasElement).parentElement as HTMLElement;
  await measure(bench, "scatterplot.10k.hover.frame", hoverer(well, 50));
  let flip = false;
  await measure(bench, "scatterplot.10k.data.frame", () => {
    flip = !flip;
    setPoints(flip ? b : a);
  });
  m.dispose();
});
