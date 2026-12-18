// Port of components/cursor/cursors.js (Forge DS snapshot 1797569150-6948).
//
// Forge cursor set — single source. Cursor.jsx draws from it; tokens/cursors.css + assets/cursors/*.svg are generated from it.
// 32×32 grid. Every body is drawn three times: soft drop shadow, 2.4px dark edge, fill — so overlapping shapes union into one outline.

export type CursorName =
  | "default"
  | "pointer"
  | "grab"
  | "grabbing"
  | "move"
  | "copy"
  | "busy"
  | "not-allowed"
  | "text"
  | "crosshair"
  | "eyedropper"
  | "zoom-in"
  | "zoom-out"
  | "ew-resize"
  | "ns-resize"
  | "nwse-resize"
  | "nesw-resize"
  | "col-resize"
  | "row-resize"
  | "place"
  | "build"
  | "repair"
  | "demolish"
  | "harvest"
  | "chop"
  | "mine"
  | "zone"
  | "move-to"
  | "rally"
  | "attack"
  | "target"
  | "guard"
  | "assign"
  | "pickup"
  | "talk";

interface CursorDef {
  /** Hotspot on the 32×32 grid. */
  hot: [number, number];
  /** Native keyword the CSS value falls back to. */
  fallback: string;
  /** Arrow/hand bodies take a player's colour. */
  tint?: boolean;
  /** Own body colour (game cursors). */
  fill?: string;
  body: string;
  extra?: string;
}

export const CURSOR_INK = {
  body: "#f1f5f9",
  edge: "#05070a",
  detail: "#3f474e",
  well: "#1a2026",
  accent: "#46c2d1",
  danger: "#e5534b",
  ok: "#52b360",
  wood: "#a07a52",
} as const;
const I = CURSOR_INK;
const ARROW = '<path d="M4 3L4 22L9 17.5L12.5 25L15.5 23.7L12.2 16.5L18.5 16.5Z"/>';
const disc = (bg?: string) =>
  `<circle cx="23" cy="23" r="6.5" fill="${I.edge}"/>${bg ? `<circle cx="23" cy="23" r="5" fill="${bg}"/>` : ""}`;
const dbl = (a: number) =>
  `<path transform="rotate(${a} 16 16)" d="M3 16L9 10L9 14L23 14L23 10L29 16L23 22L23 18L9 18L9 22Z"/>`;
const split = (a: number) =>
  `<g transform="rotate(${a} 16 16)"><path d="M2 16L8 10.5L8 14L12 14L12 18L8 18L8 21.5Z"/><path d="M30 16L24 10.5L24 14L20 14L20 18L24 18L24 21.5Z"/><rect x="13" y="6" width="2" height="20"/><rect x="17" y="6" width="2" height="20"/></g>`;
const detail = (d: string) => `<path d="${d}" stroke="${I.detail}" stroke-width="1" stroke-linecap="round" fill="none"/>`;
const LENS =
  '<circle cx="13" cy="13" r="9"/><rect x="-2" y="0" width="4" height="10" rx="1.5" transform="translate(20 20) rotate(-45)"/>';
const well = `<circle cx="13" cy="13" r="6.2" fill="${I.well}"/>`;
const bar = (x: number, y: number, w: number, h: number, c?: string) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${c || I.body}"/>`;

const rot = (a: number, s: string) => `<g transform="rotate(${a} 16 16)">${s}</g>`;
const wood = (s: string) => s.replace(/<(rect|path|circle)/g, `<$1 fill="${I.wood}"`);
const HAMMER_H = '<rect x="14.5" y="10" width="3" height="19" rx="1.5"/>';
const HAMMER_HEAD = '<path d="M6 5.5L22 4L24 6L24 9L22 11L6 9.5Z"/>';
const WRENCH = '<path d="M13.5 2.55A6 6 0 1 0 18.5 2.55L18.5 7L13.5 7Z"/><rect x="14" y="11" width="4" height="18" rx="2"/>';
const SICKLE_H = '<rect x="14.5" y="15" width="3" height="14" rx="1.5"/>';
const SICKLE_B = '<path d="M17.5 16C20.5 6 10 -0.5 3.5 8.5C10 4.5 15.5 8 14.5 16Z"/>';
const AXE_H = '<rect x="14.5" y="5" width="3" height="24" rx="1.5"/>';
const AXE_B = '<path d="M15 5L9 2.5Q4.5 8.5 9 15L15 12.5Z"/><rect x="14" y="4" width="4.5" height="9" rx="1"/>';
const PICK_H = '<rect x="14.5" y="6" width="3" height="23" rx="1.5"/>';
const PICK_HEAD = '<path d="M3 10Q16 -1 29 10L26 11Q16 5 6 11Z"/>';
const SWORD_BLADE = '<path d="M16 2L18.5 6L18.5 20L13.5 20L13.5 6Z"/>';
const SWORD_HILT =
  '<rect x="9" y="20" width="14" height="3" rx="1.5"/><rect x="14.5" y="23" width="3" height="5"/><circle cx="16" cy="29" r="2"/>';
const BRUSH_H = '<rect x="14.5" y="15" width="3" height="14" rx="1.5"/>';
const BRUSH_TIP = '<path d="M13 11.5L19 11.5L19 9Q17.5 5 16 5Q14.5 5 13 9Z"/>';
const SHIELD = '<path d="M16 3L27 7L27 15Q27 24 16 29Q5 24 5 15L5 7Z"/>';

export const CURSOR_GROUPS: [string, CursorName[]][] = [
  ["Pointer", ["default", "pointer", "grab", "grabbing", "move", "copy", "busy", "not-allowed"]],
  ["Precision", ["text", "crosshair", "eyedropper", "zoom-in", "zoom-out"]],
  ["Resize", ["ew-resize", "ns-resize", "nwse-resize", "nesw-resize", "col-resize", "row-resize"]],
  ["Game · tools", ["place", "build", "repair", "demolish", "harvest", "chop", "mine", "zone"]],
  ["Game · orders", ["move-to", "rally", "attack", "target", "guard", "assign", "pickup", "talk"]],
];

export const CURSORS: Record<CursorName, CursorDef> = {
  default: { hot: [4, 3], fallback: "default", tint: true, body: ARROW },
  pointer: {
    hot: [13, 3],
    fallback: "pointer",
    tint: true,
    body: '<rect x="11" y="2.5" width="4" height="14" rx="2"/><rect x="15" y="10" width="4" height="9" rx="2"/><rect x="19" y="11" width="4" height="9" rx="2"/><rect x="23" y="12.5" width="3.5" height="8" rx="1.75"/><rect x="11" y="15" width="15.5" height="12.5" rx="4.5"/><rect x="6" y="13" width="4" height="9" rx="2" transform="rotate(-38 8 17.5)"/>',
    extra: detail("M15 16V18.5M19 16.5V19M23 17V19.5"),
  },
  grab: {
    hot: [16, 15],
    fallback: "grab",
    tint: true,
    body: '<rect x="8.5" y="7" width="3.6" height="12" rx="1.8"/><rect x="12.4" y="4.5" width="3.6" height="13" rx="1.8"/><rect x="16.3" y="5" width="3.6" height="13" rx="1.8"/><rect x="20.2" y="7.5" width="3.6" height="12" rx="1.8"/><rect x="8.5" y="13" width="15.3" height="14" rx="5"/><rect x="4" y="13" width="3.6" height="10" rx="1.8" transform="rotate(-32 5.8 18)"/>',
    extra: detail("M12.25 13V16.5M16.15 12.5V16M20.05 13V16.5"),
  },
  grabbing: {
    hot: [16, 16],
    fallback: "grabbing",
    tint: true,
    body: '<rect x="8.5" y="10" width="3.6" height="7" rx="1.8"/><rect x="12.4" y="9" width="3.6" height="7" rx="1.8"/><rect x="16.3" y="9" width="3.6" height="7" rx="1.8"/><rect x="20.2" y="10" width="3.6" height="7" rx="1.8"/><rect x="8.5" y="13" width="15.3" height="13" rx="5"/><rect x="5.5" y="15" width="4" height="6" rx="2"/>',
    extra: detail("M12.25 11.5V14M16.15 11V13.5M20.05 11.5V14"),
  },
  move: {
    hot: [16, 16],
    fallback: "move",
    tint: true,
    body: '<rect x="15" y="6" width="2" height="20"/><rect x="6" y="15" width="20" height="2"/><path d="M16 2L21 8L11 8Z"/><path d="M16 30L21 24L11 24Z"/><path d="M2 16L8 11L8 21Z"/><path d="M30 16L24 11L24 21Z"/>',
  },
  copy: {
    hot: [4, 3],
    fallback: "copy",
    tint: true,
    body: ARROW,
    extra: disc(I.accent) + bar(22, 19.5, 2, 7, I.edge) + bar(19.5, 22, 7, 2, I.edge),
  },
  busy: {
    hot: [4, 3],
    fallback: "progress",
    tint: true,
    body: ARROW,
    extra: `${disc()}<circle cx="23" cy="23" r="3.8" fill="none" stroke="${I.accent}" stroke-width="2" stroke-dasharray="16 8" stroke-linecap="round" transform="rotate(-90 23 23)"/>`,
  },
  "not-allowed": {
    hot: [4, 3],
    fallback: "not-allowed",
    tint: true,
    body: ARROW,
    extra: `${disc()}<circle cx="23" cy="23" r="4" fill="none" stroke="${I.danger}" stroke-width="1.8"/><path d="M20.2 25.8L25.8 20.2" stroke="${I.danger}" stroke-width="1.8"/>`,
  },
  text: {
    hot: [16, 16],
    fallback: "text",
    body: '<rect x="15" y="6" width="2" height="20"/><rect x="12" y="5" width="8" height="2" rx="1"/><rect x="12" y="25" width="8" height="2" rx="1"/>',
  },
  crosshair: {
    hot: [16, 16],
    fallback: "crosshair",
    body: '<rect x="15" y="3" width="2" height="9"/><rect x="15" y="20" width="2" height="9"/><rect x="3" y="15" width="9" height="2"/><rect x="20" y="15" width="9" height="2"/><rect x="15" y="15" width="2" height="2"/>',
  },
  eyedropper: {
    hot: [6, 26],
    fallback: "crosshair",
    body: '<g transform="rotate(45 16 16)"><rect x="14" y="10" width="4" height="15"/><path d="M14 24.5L18 24.5L16.7 29.5L15.3 29.5Z"/><rect x="11.5" y="8" width="9" height="3" rx="1"/><rect x="13" y="2" width="6" height="7" rx="3"/></g>',
    extra: `<g transform="rotate(45 16 16)">${bar(15, 17, 2, 7, I.accent)}</g>`,
  },
  "zoom-in": { hot: [13, 13], fallback: "zoom-in", body: LENS, extra: well + bar(12, 9.5, 2, 7) + bar(9.5, 12, 7, 2) },
  "zoom-out": { hot: [13, 13], fallback: "zoom-out", body: LENS, extra: well + bar(9.5, 12, 7, 2) },
  "ew-resize": { hot: [16, 16], fallback: "ew-resize", body: dbl(0) },
  "ns-resize": { hot: [16, 16], fallback: "ns-resize", body: dbl(90) },
  "nwse-resize": { hot: [16, 16], fallback: "nwse-resize", body: dbl(45) },
  "nesw-resize": { hot: [16, 16], fallback: "nesw-resize", body: dbl(-45) },
  "col-resize": { hot: [16, 16], fallback: "col-resize", body: split(0) },
  "row-resize": { hot: [16, 16], fallback: "row-resize", body: split(90) },
  build: {
    hot: [9, 10],
    fallback: "pointer",
    body: rot(-45, HAMMER_H + HAMMER_HEAD),
    extra: rot(-45, wood(HAMMER_H.replace('y="10"', 'y="11.5"').replace('height="19"', 'height="17.5"'))),
  },
  repair: {
    hot: [9, 10],
    fallback: "pointer",
    body: rot(-45, WRENCH),
    extra: rot(-45, `<rect x="15" y="15" width="2" height="11" rx="1" fill="${I.detail}"/>`),
  },
  harvest: { hot: [9, 10], fallback: "pointer", body: rot(-45, SICKLE_H + SICKLE_B), extra: rot(-45, wood(SICKLE_H)) },
  chop: {
    hot: [9, 10],
    fallback: "pointer",
    body: rot(-45, AXE_H + AXE_B),
    extra: rot(-45, wood(AXE_H.replace('y="5"', 'y="13"').replace('height="24"', 'height="16"'))),
  },
  mine: {
    hot: [9, 10],
    fallback: "pointer",
    body: rot(-45, PICK_H + PICK_HEAD),
    extra: rot(-45, wood(PICK_H.replace('y="6"', 'y="9"').replace('height="23"', 'height="20"'))),
  },
  "move-to": {
    hot: [16, 24],
    fallback: "pointer",
    fill: I.accent,
    body: '<path fill-rule="evenodd" d="M5 24a11 4.5 0 1 0 22 0a11 4.5 0 1 0 -22 0Z M8 24a8 2.4 0 1 0 16 0a8 2.4 0 1 0 -16 0Z"/><path d="M16 22L22 14L18.5 14L18.5 4L13.5 4L13.5 14L10 14Z"/>',
  },
  rally: {
    hot: [9, 27],
    fallback: "pointer",
    body: '<rect x="8" y="3" width="2.5" height="24"/><path d="M10.5 4L25 8.5L10.5 13Z"/><ellipse cx="9.25" cy="27" rx="5" ry="2"/>',
    extra: `<path d="M10.5 4L25 8.5L10.5 13Z" fill="${I.accent}"/>`,
  },
  attack: {
    hot: [6, 6],
    fallback: "crosshair",
    body: rot(-45, SWORD_BLADE + SWORD_HILT),
    extra: rot(
      -45,
      `${SWORD_HILT.replace(/<(rect|circle)/g, `<$1 fill="${I.danger}"`)}<rect x="15.5" y="6" width="1" height="13" fill="${I.detail}"/>`,
    ),
  },
  guard: {
    hot: [16, 16],
    fallback: "pointer",
    body: SHIELD,
    extra: `<path d="M16 6.5L24 9.5L24 15Q24 21.5 16 25.5Q8 21.5 8 15L8 9.5Z" fill="${I.accent}"/><path d="M16 6.5L16 25.5Q8 21.5 8 15L8 9.5Z" fill="${I.edge}" opacity=".22"/>`,
  },
  assign: {
    hot: [4, 3],
    fallback: "pointer",
    tint: true,
    body: ARROW,
    extra: `${disc(I.accent)}<circle cx="23" cy="20.8" r="1.9" fill="${I.edge}"/><path d="M19.6 26.2Q19.6 23 23 23Q26.4 23 26.4 26.2Z" fill="${I.edge}"/>`,
  },
  talk: {
    hot: [6, 27],
    fallback: "pointer",
    body: '<rect x="4" y="4" width="24" height="17" rx="5"/><path d="M8 19L6 27.5L15 20Z"/>',
    extra: `<circle cx="10.5" cy="12.5" r="1.7" fill="${I.detail}"/><circle cx="16" cy="12.5" r="1.7" fill="${I.detail}"/><circle cx="21.5" cy="12.5" r="1.7" fill="${I.detail}"/>`,
  },
  zone: {
    hot: [9, 10],
    fallback: "crosshair",
    body: rot(-45, `${BRUSH_H}<rect x="13" y="11" width="6" height="4.5" rx="1"/>${BRUSH_TIP}`),
    extra: rot(
      -45,
      `${wood(BRUSH_H)}${BRUSH_TIP.replace("<path", `<path fill="${I.accent}"`)}<rect x="13" y="13" width="6" height="1" fill="${I.detail}"/>`,
    ),
  },
  pickup: {
    hot: [16, 15],
    fallback: "grab",
    tint: true,
    body: '<rect x="8.5" y="7" width="3.6" height="12" rx="1.8"/><rect x="12.4" y="4.5" width="3.6" height="13" rx="1.8"/><rect x="16.3" y="5" width="3.6" height="13" rx="1.8"/><rect x="20.2" y="7.5" width="3.6" height="12" rx="1.8"/><rect x="8.5" y="13" width="15.3" height="14" rx="5"/><rect x="4" y="13" width="3.6" height="10" rx="1.8" transform="rotate(-32 5.8 18)"/>',
    extra: `${detail("M12.25 13V16.5M16.15 12.5V16M20.05 13V16.5")}${disc(I.accent)}<path d="M23 19.3L26.3 23L24.1 23L24.1 26.6L21.9 26.6L21.9 23L19.7 23Z" fill="${I.edge}"/>`,
  },
  place: {
    hot: [16, 16],
    fallback: "crosshair",
    fill: I.accent,
    body: '<path d="M4 4H12V6.5H6.5V12H4Z"/><path d="M28 4H20V6.5H25.5V12H28Z"/><path d="M4 28H12V25.5H6.5V20H4Z"/><path d="M28 28H20V25.5H25.5V20H28Z"/><rect x="15" y="12" width="2" height="8"/><rect x="12" y="15" width="8" height="2"/>',
  },
  target: {
    hot: [16, 16],
    fallback: "crosshair",
    fill: I.danger,
    body: '<path fill-rule="evenodd" d="M5.5 16a10.5 10.5 0 1 0 21 0a10.5 10.5 0 1 0 -21 0Z M8.2 16a7.8 7.8 0 1 0 15.6 0a7.8 7.8 0 1 0 -15.6 0Z"/><rect x="15" y="2" width="2" height="8"/><rect x="15" y="22" width="2" height="8"/><rect x="2" y="15" width="8" height="2"/><rect x="22" y="15" width="8" height="2"/><rect x="15" y="15" width="2" height="2"/>',
  },
  demolish: {
    hot: [4, 3],
    fallback: "not-allowed",
    tint: true,
    body: ARROW,
    extra: `${disc(I.danger)}<path d="M20.8 20.8L25.2 25.2M25.2 20.8L20.8 25.2" stroke="${I.edge}" stroke-width="2" stroke-linecap="round"/>`,
  },
};

const def = (name: string): CursorDef => CURSORS[name as CursorName] || CURSORS.default;

export function cursorSvg(name: CursorName, fill?: string): string {
  const c = def(name);
  const f = (c.tint && fill) || c.fill || I.body;
  return (
    '<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">' +
    `<g fill="#000" stroke="#000" stroke-width="3" stroke-linejoin="round" opacity=".32" transform="translate(.8 1.4)">${c.body}</g>` +
    `<g fill="${I.edge}" stroke="${I.edge}" stroke-width="2.4" stroke-linejoin="round">${c.body}</g>` +
    `<g fill="${f}">${c.body}</g>${c.extra || ""}</svg>`
  );
}
export const cursorUrl = (name: CursorName, fill?: string): string =>
  `data:image/svg+xml,${encodeURIComponent(cursorSvg(name, fill))}`;
/** CSS `cursor` value with hotspot and native fallback. Pass `fill` to tint arrow/hand cursors (remote players). */
export const cursorCss = (name: CursorName, fill?: string): string => {
  const c = def(name);
  return `url("${cursorUrl(name, fill)}") ${c.hot[0]} ${c.hot[1]}, ${c.fallback}`;
};
/** Hotspot of a cursor on its 32×32 grid (unknown names give the default arrow's). */
export const cursorHotspot = (name: CursorName): [number, number] => def(name).hot;
