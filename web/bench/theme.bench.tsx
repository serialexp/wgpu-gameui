// A Forge ↔ Overlay switch over a heavy page: the lists at 10 000 rows, the canvas charts at
// 10 000 points, a 2 000-node graph and the Timeline rig, all mounted. The switch is one attribute
// write; what it costs is the restyle of everything mounted and the canvases repainting in the new
// colours (docs/design/forge-web.md, "Themes" → "Switching", and "Performance").

import { beforeAll, test } from "vitest";
import { Console } from "../packages/forge-solid/src/chrome/Console.tsx";
import { BarChart } from "../packages/forge-solid/src/data/BarChart.tsx";
import { ListView } from "../packages/forge-solid/src/data/ListView.tsx";
import { ScatterPlot } from "../packages/forge-solid/src/data/ScatterPlot.tsx";
import { Table } from "../packages/forge-solid/src/data/Table.tsx";
import { Tree } from "../packages/forge-solid/src/data/Tree.tsx";
import { setTheme } from "../packages/forge-solid/src/foundation/theme.tsx";
import { NodeCanvas } from "../packages/forge-solid/src/graph/NodeCanvas.tsx";
import {
  bars,
  barSeries,
  consoleLines,
  graphGrid,
  listItems,
  SCALE as N,
  scatterPoints,
  tableRows,
  timelineRig,
  treeNodes,
} from "../packages/forge-solid/src/scale.test-util.ts";
import { Timeline } from "../packages/forge-solid/src/timeline/Timeline.tsx";
import { loadForge, measure, mount, settle } from "./harness.tsx";

beforeAll(loadForge);

test("theme switch", async ({ bench }) => {
  const items = listItems(N);
  const nodes = treeNodes(N);
  const rows = tableRows(N);
  const lines = consoleLines(N);
  const b = bars(N);
  const pts = scatterPoints(N);
  const g = graphGrid(40, 50);
  const rig = timelineRig(200, 2400, 2);
  const columns = [
    { id: "name", label: "Name" },
    { id: "size", label: "Size" },
  ];
  const panel = { height: "300px", width: "420px", display: "flex", "flex-direction": "column" } as const;
  const scroller = { height: "300px", width: "420px", "overflow-y": "auto" } as const;
  const m = mount(() => (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
      <div style={panel}>
        <ListView items={items} />
      </div>
      <div style={scroller}>
        <Tree nodes={nodes} defaultOpen={{ root: true }} />
      </div>
      <div style={scroller}>
        <Table columns={columns} rows={rows} />
      </div>
      <Console lines={lines} height={300} />
      <div style={{ width: "900px" }}>
        <BarChart bars={b} series={barSeries} />
      </div>
      <div style={{ width: "400px" }}>
        <ScatterPlot points={pts} />
      </div>
      <NodeCanvas defaultGraph={g} defaultView={{ x: 0, y: 0, zoom: 1 }} style={{ width: "800px", height: "500px" }} />
      <div style={{ width: "900px" }}>
        <Timeline tracks={rig} length={2400} height={320} />
      </div>
    </div>
  ));
  await settle();
  let flip = false;
  await measure(bench, "theme.heavypage.switch.frame", () => {
    flip = !flip;
    setTheme(flip ? "overlay" : "forge");
  });
  setTheme("forge");
  m.dispose();
});
