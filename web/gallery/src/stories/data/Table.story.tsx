import { Table, type TableRow } from "@aeolun/forge-solid";
import { createMemo, createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/Table"];

const COLUMNS = [
  { id: "name", label: "Asset" },
  { id: "voxels", label: "Voxels" },
  { id: "size", label: "Size" },
];

const ROWS: TableRow[] = [
  { id: "a", name: "harbour_crane", voxels: 182_340, size: 412 },
  { id: "b", name: "quay_lamp", voxels: 2_210, size: 9 },
  { id: "c", name: "tug_otter", voxels: 64_900, size: 151 },
  { id: "d", name: "container_stack", voxels: 96_000, size: 208 },
  { id: "e", name: "bollard", voxels: 640, size: 3 },
];

const MANY: TableRow[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: `r${i}`,
  name: `chunk_${String(i).padStart(5, "0")}`,
  voxels: (i * 7919) % 50_000,
  size: (i * 104_729) % 900,
}));

function sorted(rows: TableRow[], by: string) {
  return [...rows].sort((a, b) => (by === "name" ? String(a.name).localeCompare(String(b.name)) : b[by] - a[by]));
}

export default function TableStory() {
  const [sort, setSort] = createSignal("voxels");
  const [sel, setSel] = createSignal("c");
  const rows = createMemo(() => sorted(ROWS, sort()));
  const [bigSort, setBigSort] = createSignal("name");
  const bigRows = createMemo(() => sorted(MANY, bigSort()));
  const [bigSel, setBigSel] = createSignal<string | undefined>(undefined);
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <div class="story-block" style={{ width: "340px" }}>
        <Caption>click a header to sort · click a row to select</Caption>
        <Table
          columns={COLUMNS}
          rows={rows()}
          sort={sort()}
          onSort={setSort}
          selected={sel()}
          onSelect={setSel}
          render={(c, r) => (c.id === "voxels" ? r.voxels.toLocaleString("en") : c.id === "size" ? `${r.size} KB` : r[c.id])}
        />
      </div>
      <div class="story-block" style={{ width: "340px" }}>
        <Caption>10 000 rows in a 240px scroller</Caption>
        <div style={{ height: "240px", "overflow-y": "auto" }}>
          <Table columns={COLUMNS} rows={bigRows()} sort={bigSort()} onSort={setBigSort} selected={bigSel()} onSelect={setBigSel} />
        </div>
      </div>
    </div>
  );
}
