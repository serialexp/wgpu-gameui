// The upstream settings card's schema: three tabs of typed rows, a Build section with an action
// key, a disabled setting, paths under the demo file system and a keymap. A function, because the
// action key is an element and must be created inside the story's owner.
import { Key, type SettingsTab } from "@aeolun/forge-solid";

const AddKey = (p: { children: string }) => (
  <Key tone="ghost" pad="0 8px" fontSize={10.5} faceStyle={{ height: "18px" }}>
    {p.children}
  </Key>
);

export const settingsSchema = (): SettingsTab[] => [
  {
    id: "editor",
    label: "Editor",
    pages: [
      {
        id: "general",
        label: "General",
        glyph: "⚙",
        sections: [
          {
            title: "Interface",
            settings: [
              { key: "ui.scale", label: "Interface Scale", type: "enum", options: ["90%", "100%", "125%", "150%"], default: "100%", restart: true },
              { key: "ui.units", label: "Units", type: "choice", options: ["m", "cm", "ft"], default: "m" },
              {
                key: "ui.tooltips",
                label: "Show Tooltips",
                description: "Hover a control for 600 ms to see its name and shortcut.",
                type: "toggle",
                default: true,
              },
            ],
          },
          {
            title: "Autosave",
            settings: [
              { key: "save.auto", label: "Autosave", type: "toggle", default: true },
              {
                key: "save.every",
                label: "Interval",
                description: "Autosave writes a sibling .autosave file and never overwrites the scene.",
                type: "number",
                unit: "min",
                min: 1,
                max: 60,
                default: 5,
              },
              { key: "save.dir", label: "Backup Folder", type: "path", default: "/exports" },
            ],
          },
        ],
      },
      {
        id: "viewport",
        label: "Viewport",
        glyph: "◳",
        sections: [
          {
            title: "Camera",
            settings: [
              { key: "vp.fov", label: "Field of View", type: "slider", min: 30, max: 120, precision: 0, unit: "°", default: 60 },
              { key: "vp.speed", label: "Fly Speed", type: "slider", min: 0.5, max: 20, precision: 1, unit: "m/s", default: 6 },
              { key: "vp.invert", label: "Invert Y", type: "toggle", default: false },
            ],
          },
          {
            title: "Grid",
            settings: [
              { key: "grid.size", label: "Grid Size", type: "number", step: 0.25, precision: 2, unit: "m", default: 1 },
              { key: "grid.color", label: "Grid Colour", type: "color", default: "#2b3137" },
              { key: "grid.fade", label: "Fade With Distance", type: "toggle", default: true },
            ],
          },
        ],
      },
      {
        id: "input",
        label: "Input",
        glyph: "⌖",
        sections: [
          {
            title: "Mouse",
            settings: [
              { key: "in.orbit", label: "Orbit Button", type: "enum", options: ["Middle", "Right", "Alt + Left"], default: "Middle" },
              { key: "in.zoom", label: "Zoom Sensitivity", type: "slider", min: 0.1, max: 3, precision: 1, default: 1 },
              {
                key: "in.tablet",
                label: "Tablet Pressure",
                description: "Needs a connected pen tablet.",
                type: "toggle",
                default: false,
                disabled: true,
                reason: "No tablet detected",
              },
            ],
          },
        ],
      },
    ],
  },
  {
    id: "project",
    label: "Project",
    pages: [
      {
        id: "build",
        label: "Build",
        glyph: "▣",
        sections: [
          {
            title: "Output",
            action: <AddKey>Add Target</AddKey>,
            settings: [
              { key: "build.out", label: "Output Folder", type: "path", default: "/build" },
              { key: "build.name", label: "Package Name", type: "text", mono: true, default: "level_01" },
              { key: "build.compress", label: "Compression", type: "enum", options: ["None", "LZ4", "Zstd"], default: "LZ4" },
            ],
          },
        ],
      },
      {
        id: "render",
        label: "Rendering",
        glyph: "☀",
        sections: [
          {
            title: "Lighting",
            settings: [
              { key: "r.lm", label: "Lightmap Resolution", type: "enum", options: ["512", "1024", "2048", "4096"], default: "1024" },
              { key: "r.shadows", label: "Shadow Quality", type: "choice", options: ["Low", "Med", "High"], default: "Med" },
              { key: "r.ao", label: "Ambient Occlusion", type: "toggle", default: true },
            ],
          },
        ],
      },
      {
        id: "sprites",
        label: "Sprites",
        glyph: "▦",
        sections: [
          {
            title: "Animation",
            settings: [
              { key: "sp.fps", label: "Default Frame Rate", type: "number", unit: "fps", min: 1, max: 60, default: 12 },
              {
                key: "sp.filter",
                label: "Texture Filter",
                description: "Nearest keeps pixel art crisp at any zoom.",
                type: "choice",
                options: ["Nearest", "Linear"],
                default: "Nearest",
              },
              {
                key: "sp.atlas",
                label: "Default Atlas",
                type: "path",
                pathKind: "file",
                accept: ["png", "psd"],
                default: "",
                placeholder: "none",
              },
              { key: "sp.ppu", label: "Pixels Per Unit", type: "number", min: 1, default: 16 },
            ],
          },
        ],
      },
    ],
  },
  {
    id: "keymap",
    label: "Keymap",
    pages: [
      {
        id: "tools",
        label: "Tools",
        glyph: "✥",
        sections: [
          {
            title: "Transform",
            settings: [
              { key: "k.move", label: "Move Tool", type: "keybind", default: ["W"] },
              { key: "k.rotate", label: "Rotate Tool", type: "keybind", default: ["E"] },
              { key: "k.scale", label: "Scale Tool", type: "keybind", default: ["R"] },
            ],
          },
        ],
      },
      {
        id: "global",
        label: "Global",
        glyph: "⌘",
        sections: [
          {
            title: "Commands",
            settings: [
              { key: "k.palette", label: "Command Palette", type: "keybind", default: ["Ctrl", "K"] },
              { key: "k.save", label: "Save", type: "keybind", default: ["Ctrl", "S"] },
              { key: "k.frame", label: "Frame Selection", type: "keybind", default: ["F"] },
            ],
          },
        ],
      },
    ],
  },
];
