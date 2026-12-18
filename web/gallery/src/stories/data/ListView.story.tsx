import { Button, type ListItem, ListView, type VirtualHandle } from "@aeolun/forge-solid";
import { createMemo, createSignal } from "solid-js";
import { Caption } from "../../storyKit.tsx";

export const claims = ["data/ListView"];

const GROUPS = [
  {
    id: "voxel",
    label: "voxel",
    thumb: { name: "voxel" },
    rows: [
      { id: "s1", label: "Port the Data components", sub: "~/Projects/wgpu-gameui", meta: "2m" },
      { id: "s2", label: "Fix the hull flooding seam", sub: "~/Projects/voxel", meta: "1h" },
      { id: "s3", label: "Archived: legacy bevy editor", sub: "bin-legacy/", meta: "3d", disabled: true, reason: "Archived" },
    ],
    older: 12,
  },
  {
    id: "gothab",
    label: "gothab",
    thumb: { name: "gothab" },
    rows: [
      { id: "s4", label: "Mirror push retries", sub: "~/Projects/gothab", meta: "5h" },
      { id: "s5", label: "LFS-free large blobs", sub: "~/Projects/gothab", meta: "1d" },
    ],
    older: 0,
  },
];

function Grouped() {
  const [closed, setClosed] = createSignal<Record<string, boolean>>({});
  const [all, setAll] = createSignal<Record<string, boolean>>({});
  const [sel, setSel] = createSignal("s1");
  const items = createMemo(() => {
    const out: ListItem[] = [];
    for (const g of GROUPS) {
      out.push({ id: g.id, kind: "header", label: g.label, thumb: g.thumb, meta: g.rows.length + g.older, collapsed: closed()[g.id] });
      if (closed()[g.id]) continue;
      out.push(...g.rows);
      if (g.older && all()[g.id])
        for (let i = 0; i < g.older; i++)
          out.push({ id: `${g.id}-old${i}`, label: `Older session ${i + 1}`, sub: "~/Projects/voxel", meta: `${i + 4}d` });
      else if (g.older) out.push({ id: `${g.id}-more`, kind: "more", label: `${g.older} older` });
    }
    return out;
  });
  const toggle = (id: string) => {
    if (id.endsWith("-more")) setAll((a) => ({ ...a, [id.replace(/-more$/, "")]: true }));
    else setClosed((c) => ({ ...c, [id]: !c[id] }));
  };
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>two-line, grouped · ↑/↓ skip headers and the archived row · ←/→ fold a group</Caption>
      <div style={{ height: "250px", display: "flex", "flex-direction": "column" }}>
        <ListView items={items()} selected={sel()} onSelect={setSel} onExpand={toggle} twoLine highlight="the" />
      </div>
    </div>
  );
}

const MANY: ListItem[] = Array.from({ length: 10_000 }, (_, i) => ({
  id: `f${i}`,
  label: `asset_${String(i).padStart(5, "0")}.vox`,
  glyph: "cube",
  meta: `${(i * 37) % 900} KB`,
  mono: true,
}));

function TenThousand() {
  const [sel, setSel] = createSignal("f0");
  let list: VirtualHandle | undefined;
  return (
    <div class="story-block" style={{ width: "320px" }}>
      <Caption>10 000 rows, virtualised · only the rows in view are mounted</Caption>
      <div style={{ height: "220px", display: "flex", "flex-direction": "column" }}>
        <ListView items={MANY} selected={sel()} onSelect={setSel} ref={(h) => (list = h)} />
      </div>
      <div class="story-row">
        <Button
          onClick={() => {
            setSel("f9000");
            list?.scrollToIndex(9000);
          }}
        >
          Jump to 9000
        </Button>
        <span class="story-caption">{`selected ${sel()}`}</span>
      </div>
    </div>
  );
}

export default function ListViewStory() {
  return (
    <div class="story-row story-row-start" style={{ gap: "28px" }}>
      <Grouped />
      <TenThousand />
      <div class="story-block" style={{ width: "220px" }}>
        <Caption>empty</Caption>
        <div style={{ height: "120px", display: "flex", "flex-direction": "column" }}>
          <ListView items={[]} empty={'No projects match "zz"'} />
        </div>
      </div>
    </div>
  );
}
