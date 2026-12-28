import { type CodeDiagnostic, CodeEditor } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["code/CodeEditor"];

const START = `-- tool: spawn crates where the player looks
local count = 0

function on_use(player)
  local hit = raycast(player.eye, player.look, 30)
  if hit then
    spawn("crate", hit.x, hit.y + 0.5)
    count = count + 1
  end
  print(plyer.name, count)
end
`;

const DIAGS: CodeDiagnostic[] = [
  { line: 10, col: 9, severity: "error", message: "unknown global 'plyer'", code: "E0425" },
  { line: 2, col: 7, severity: "warning", message: "'count' is shadowed by a later local" },
];

const COMPLETIONS = [
  { label: "spawn", kind: "function" as const, detail: "(kind, x, y)" },
  { label: "raycast", kind: "function" as const, detail: "(from, dir, max)" },
  { label: "player", kind: "variable" as const, detail: "Player" },
];

// 100 000 lines: only the rows the box shows are mounted, and a keystroke re-tokenizes a line.
const BIG = (() => {
  const out: string[] = [];
  for (let i = 0; i < 100000; i++) out.push(`    let v${i} = fold(v${i - 1 < 0 ? 0 : i - 1}, ${i}); // ${i}`);
  return `fn main() {\n${out.join("\n")}\n}\n`;
})();

// Past the size that opens without asking.
const HUGE = "0,".repeat(3_000_000);

export default function CodeEditorStory() {
  const [src, setSrc] = createSignal(START);
  return (
    <>
      <Row caption="lua · diagnostics (hover the squiggle or the gutter dot) · Ctrl-Space completes" align="start">
        <div style={{ width: "520px" }}>
          <CodeEditor value={src()} onChange={setSrc} language="lua" diagnostics={DIAGS} completions={COMPLETIONS} />
        </div>
      </Row>
      <Row caption="placeholder, no status strip · 100 000-line rust document" align="start">
        <div style={{ width: "300px" }}>
          <CodeEditor language="wgsl" placeholder="// write a shader…" status={false} height={140} />
        </div>
        <div style={{ width: "520px" }}>
          <CodeEditor defaultValue={BIG} language="rust" height={240} />
        </div>
      </Row>
      <Row caption="a 6 MB text asks before it opens" align="start">
        <div style={{ width: "520px" }}>
          <CodeEditor defaultValue={HUGE} height={200} />
        </div>
        <div style={{ width: "300px" }}>
          <CodeEditor defaultValue={HUGE} height={140} />
        </div>
      </Row>
    </>
  );
}
