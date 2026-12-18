import { CommandPalette, Key, Keycap, type PaletteCommand } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["palette/CommandPalette"];

const CMDS: PaletteCommand[] = [
  { id: "new", label: "New Level", group: "file", keys: ["Ctrl", "N"] },
  { id: "open", label: "Open…", group: "file", keys: ["Ctrl", "O"] },
  { id: "save", label: "Save", group: "file", keys: ["Ctrl", "S"], hint: "Write Level_01.scene" },
  { id: "saveas", label: "Save As…", group: "file", keys: ["Ctrl", "⇧", "S"] },
  { id: "export", label: "Export Package…", group: "file", keywords: ["build", "ship"] },
  { id: "undo", label: "Undo", group: "edit", keys: ["Ctrl", "Z"], hint: "last: tool move" },
  { id: "dup", label: "Duplicate", group: "edit", glyph: "⎘", keys: ["Ctrl", "D"], hint: "Copy Bridge_A in place" },
  { id: "paste", label: "Paste", group: "edit", keys: ["Ctrl", "V"], disabled: true, reason: "Clipboard is empty" },
  { id: "grid", label: "Toggle Grid", group: "view", glyph: "⌗", keys: ["G"] },
  { id: "frame", label: "Frame Selection", group: "view", glyph: "⌖", keys: ["F"], hint: "Fit Bridge_A in the viewport" },
  { id: "wire", label: "Toggle Wireframe", group: "view", glyph: "▢" },
  { id: "move", label: "Move Tool", group: "tools", glyph: "✥", keys: ["W"] },
  { id: "rotate", label: "Rotate Tool", group: "tools", glyph: "⟳", keys: ["E"] },
  { id: "scale", label: "Scale Tool", group: "tools", glyph: "⤢", keys: ["R"] },
  { id: "bake", label: "Bake Lightmaps", group: "build", glyph: "☀", hint: "Lightmaps are stale · 12 lights" },
  { id: "clear", label: "Clear Baked Data", group: "build" },
];

const STATUS = {
  position: "absolute",
  left: 0,
  right: 0,
  bottom: 0,
  height: "26px",
  display: "flex",
  "align-items": "center",
  gap: "14px",
  padding: "0 10px",
  background: "var(--surface-status)",
  "border-top": "1px solid var(--rule)",
  "font-family": "var(--font-mono)",
  "font-size": "var(--text-meta)",
  color: "var(--ink-muted)",
} as const;

export default function CommandPaletteStory() {
  const [open, setOpen] = createSignal(true);
  const [last, setLast] = createSignal("tool move");
  const [recent, setRecent] = createSignal(["bake", "frame", "dup"]);
  const key = (e: KeyboardEvent) => {
    if ((e.ctrlKey || e.metaKey) && (e.key === "k" || (e.shiftKey && e.key.toLowerCase() === "p"))) {
      e.preventDefault();
      setOpen(true);
    }
  };
  window.addEventListener("keydown", key);
  onCleanup(() => window.removeEventListener("keydown", key));
  const run = (id: string) => {
    const c = CMDS.find((x) => x.id === id);
    if (c) setLast(c.label.toLowerCase().replace("…", ""));
    setRecent((r) => [id, ...r.filter((x) => x !== id)].slice(0, 3));
  };
  return (
    <Row caption="type to filter · ↑↓ · Enter runs · Esc closes · Ctrl+K reopens · recent group when empty" align="start">
      <div style={{ position: "relative", width: "640px", height: "440px", overflow: "hidden", background: "var(--surface-viewport)" }}>
        <div style={STATUS}>
          <span>last: {last()}</span>
          <span style={{ "margin-left": "auto", display: "flex", gap: "6px", "align-items": "center" }}>
            <Key tone="ghost" pad="0 6px" fontSize={10} faceStyle={{ height: "16px" }} onClick={() => setOpen(true)}>
              Open
            </Key>
            <Keycap variant="flat" keys={["Ctrl", "K"]} />
            commands
          </span>
        </div>
        <CommandPalette inline open={open()} commands={CMDS} recent={recent()} onRun={run} onClose={() => setOpen(false)} />
      </div>
    </Row>
  );
}
