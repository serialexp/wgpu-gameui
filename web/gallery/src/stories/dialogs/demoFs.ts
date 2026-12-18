// Demo filesystem for the FileDialog stories (upstream components/dialogs/fileDemoFs.js). Not part
// of the system. `fs` reads a version signal, so a folder made with `mkdir` shows up in the
// dialog's listing (FileDialog calls `fs` in a tracking scope).
import type { FileEntry, FileFavourite, FileListing, FilePlace } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";

export const NOW = new Date(2026, 9, 7, 14, 20).getTime();
const H = 36e5;
const D = 864e5;
const g = (a: number, b: number) => ({
  fill: `linear-gradient(135deg, oklch(0.5 0.08 ${a}), oklch(0.3 0.06 ${b}))`,
});
const f = (name: string, size: number, ago: number, x?: Partial<FileEntry>): FileEntry => ({
  name,
  kind: "file",
  size,
  modified: NOW - ago,
  ...x,
});
const d = (name: string, count: number | undefined, ago: number, x?: Partial<FileEntry>): FileEntry => ({
  name,
  kind: "folder",
  count,
  modified: NOW - ago,
  ...x,
});

/** A folder of `n` generated files, for the virtualised listing. */
export function bigFolder(n: number): FileEntry[] {
  const exts = ["lvl", "prefab", "png", "lua"];
  const out: FileEntry[] = [];
  for (let i = 0; i < n; i++)
    out.push(f(`tile_${String(i).padStart(5, "0")}.${exts[i % 4]}`, 1000 + ((i * 7919) % 900000), (i % 97) * H));
  return out;
}

const tree: Record<string, FileListing> = {
  "": [
    d("levels", 11, 2 * H),
    d("textures", 9, 3 * D),
    d("audio", 42, 12 * D),
    d("scripts", 18, 5 * H),
    d("exports", 3, 30 * D),
    d("empty", 0, 60 * D),
    d("locked", undefined, 90 * D),
    d("slow", undefined, 4 * D),
    d("tiles", 10000, 1 * D),
    f("forge.project", 2140, 2 * H),
    f(".gitignore", 312, 40 * D),
    f("README.md", 4810, 9 * D),
  ],
  levels: [
    d("archive", 6, 21 * D),
    d(".autosave", 4, 20 * 60e3),
    f("city_block_07.lvl", 18.4e6, 25 * 60e3, {
      thumb: g(220, 260),
      info: [
        ["Cells", "48 × 48"],
        ["Version", "v14"],
      ],
    }),
    f("city_block_08.lvl", 16.9e6, 26 * H, {
      thumb: g(200, 240),
      info: [
        ["Cells", "48 × 48"],
        ["Version", "v9"],
      ],
    }),
    f("harbour.lvl", 31.2e6, 3 * D, { thumb: g(180, 230), info: [["Cells", "64 × 64"]] }),
    f("tutorial.lvl", 2.1e6, 44 * D, { thumb: g(140, 200) }),
    f("lamp_post.prefab", 88e3, 6 * H),
    f("bollard.prefab", 41e3, 6 * H),
    f("crate_stack.prefab", 230e3, 9 * D),
    f("harbour.lvl.bak", 30.8e6, 4 * D),
    f("notes.txt", 1300, 2 * D),
    f("README.md", 900, 50 * D),
  ],
  "levels/archive": [
    f("city_block_06.lvl", 15e6, 21 * D),
    f("city_block_05.lvl", 14e6, 40 * D),
    f("proto_01.lvl", 3e6, 300 * D),
    f("proto_02.lvl", 3.2e6, 290 * D),
    f("old_lamp.prefab", 60e3, 120 * D),
    f("old_crate.prefab", 50e3, 120 * D),
  ],
  "levels/.autosave": [f("city_block_07.1.lvl", 18e6, 20 * 60e3), f("city_block_07.2.lvl", 18e6, 50 * 60e3)],
  textures: [
    d("ui", 24, 2 * D),
    f("asphalt_01.ktx2", 5.6e6, 3 * D, {
      thumb: { fill: "repeating-linear-gradient(45deg,#2a2d30 0 3px,#33373a 3px 6px)" },
      info: [
        ["Size", "2048 × 2048"],
        ["Mips", "12"],
      ],
    }),
    f("asphalt_01_n.ktx2", 5.6e6, 3 * D, {
      thumb: { fill: "linear-gradient(135deg,#7f7fff,#8080d0)" },
      info: [["Size", "2048 × 2048"]],
    }),
    f("brick_red.png", 3.1e6, 8 * D, { thumb: { fill: "repeating-linear-gradient(0deg,#6a2e24 0 5px,#3b1a15 5px 6px)" } }),
    f("brick_red_n.png", 3e6, 8 * D, { thumb: { fill: "linear-gradient(135deg,#8a8aff,#7070c0)" } }),
    f("sky_dusk.exr", 48e6, 15 * D, {
      thumb: { fill: "linear-gradient(180deg,#26334f,#c46a4a)" },
      info: [
        ["Size", "4096 × 2048"],
        ["Format", "RGBA half"],
      ],
    }),
    f("sky_noon.exr", 47e6, 15 * D, { thumb: { fill: "linear-gradient(180deg,#3d6fa8,#cfe3f2)" } }),
    f("decal_arrow.tga", 260e3, 30 * D, { thumb: { fill: "radial-gradient(circle,#e8e8e8 30%,#202326 32%)" } }),
    f("graffiti_set.psd", 92e6, 60 * D),
    f("swatches.png", 40e3, 2 * D, { thumb: { fill: "linear-gradient(90deg,#c94 0 33%,#4a9 33% 66%,#58c 66%)" } }),
  ],
  "textures/ui": [],
  scripts: [f("spawn.lua", 4100, 5 * H), f("traffic.lua", 12e3, 2 * D), f("weather.lua", 6400, 7 * D)],
  audio: [],
  exports: [d("2026-09", 4, 30 * D), d("2026-10", 2, 3 * D)],
  "exports/2026-09": [],
  "exports/2026-10": [],
  empty: [],
  locked: { error: "EACCES: permission denied, scandir 'forge/locked'" },
  slow: null,
  tiles: bigFolder(10000),
};

const [version, setVersion] = createSignal(0);

export function demoFs(p: string[]): FileListing {
  version();
  const k = p.join("/");
  return k in tree ? tree[k] : { error: `No such folder: ${k}` };
}

export function mkdir(p: string[], n: string): void {
  const k = p.join("/");
  const at = tree[k];
  if (!Array.isArray(at)) return;
  tree[k] = [...at, { name: n, kind: "folder", count: 0, modified: Date.now() }];
  tree[k ? `${k}/${n}` : n] = [];
  setVersion((v) => v + 1);
}

export const places: FilePlace[] = [
  { label: "forge", path: [], glyph: "◆" },
  { label: "Levels", path: ["levels"] },
  { label: "Textures", path: ["textures"] },
  { label: "Exports", path: ["exports"] },
];
export const favourites: FileFavourite[] = [{ path: ["levels", "archive"], label: "Level archive" }, { path: ["textures", "ui"] }];
const at = (k: string, i: number) => (tree[k] as FileEntry[])[i];
export const recent: FileEntry[] = [
  { ...at("levels", 2), dir: ["levels"] },
  { ...at("textures", 6), dir: ["textures"] },
  { ...at("scripts", 0), dir: ["scripts"] },
  { ...at("levels", 6), dir: ["levels"] },
];
