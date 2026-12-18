import { Console, type ConsoleLevel, type ConsoleLine, DockPanel, Switch } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/Console"];

const SEED: ConsoleLine[] = [
  { t: "14:02:11", level: "info", source: "boot", msg: "Forge editor 0.6.0 started" },
  { t: "14:02:11", level: "debug", source: "gpu", msg: "Adapter: Radeon RX 7900 XTX (Vulkan)" },
  { t: "14:02:12", level: "info", source: "io", msg: "Loaded Level_01.scene (2 184 objects)" },
  { t: "14:02:13", level: "warn", source: "assets", msg: "Texture rock_02.png is not a power of two" },
  { t: "14:02:13", level: "warn", source: "assets", msg: "Texture rock_02.png is not a power of two" },
  { t: "14:02:13", level: "warn", source: "assets", msg: "Texture rock_02.png is not a power of two" },
  {
    t: "14:02:15",
    level: "error",
    source: "shader",
    msg: "foam.wgsl:42: unknown identifier 'foam_mask'",
    detail: "error: unknown identifier 'foam_mask'\n  ┌─ foam.wgsl:42:13\n  │\n42│   let m = foam_mask(uv);\n  │           ^^^^^^^^^ not found in this scope",
  },
  { t: "14:02:16", level: "info", source: "io", msg: "Autosave enabled (every 5 min)" },
];
const STREAM: [ConsoleLevel, string, string][] = [
  ["info", "physics", "Step 16.6 ms, 412 bodies awake"],
  ["debug", "gpu", "Uploaded 3 dirty chunks (184 KB)"],
  ["warn", "net", "Peer 2 lagging 180 ms"],
  ["info", "io", "Autosaved Level_01.scene"],
];

export default function ConsoleStory() {
  const [lines, setLines] = createSignal(SEED);
  const [streaming, setStreaming] = createSignal(false);
  let n = 0;
  const timer = setInterval(() => {
    if (!streaming()) return;
    const [level, source, msg] = STREAM[n++ % STREAM.length];
    setLines((l) => [...l, { t: new Date().toTimeString().slice(0, 8), level, source, msg }]);
  }, 700);
  onCleanup(() => clearInterval(timer));
  const big = Array.from({ length: 10_000 }, (_, i) => ({
    t: "09:00:00",
    level: (["info", "debug", "warn", "info", "error"] as ConsoleLevel[])[i % 5],
    source: "bulk",
    msg: `Line ${i} of a 10 000-line log — only the rows in view are mounted`,
  }));
  return (
    <>
      <Row caption="in a dock · stream new lines (scroll up to see ↓ n new)" align="start">
        <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
          <label style={{ display: "flex", "align-items": "center", gap: "8px", "font-size": "11px", color: "var(--ink-body-2)" }}>
            <Switch on={streaming()} onChange={setStreaming} />
            stream new lines
          </label>
          <DockPanel tabs={["Console", "Output"]} value="Console" width={620} height={240}>
            <Console lines={lines()} onClear={() => setLines([])} />
          </DockPanel>
        </div>
      </Row>
      <Row caption="10 000 lines · virtualised" align="start">
        <div style={{ width: "620px" }}>
          <Console lines={big} height={220} defaultLevels={{ debug: true, info: true, warn: true, error: true }} />
        </div>
      </Row>
    </>
  );
}
