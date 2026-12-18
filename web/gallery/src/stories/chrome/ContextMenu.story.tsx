import { ContextMenu } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["chrome/ContextMenu"];

const ITEMS = [
  { label: "Cut", shortcut: "Ctrl X" },
  { label: "Copy", shortcut: "Ctrl C" },
  { label: "Paste", shortcut: "Ctrl V", disabled: true, reason: "Clipboard is empty" },
  { separator: true },
  { label: "Duplicate", shortcut: "Ctrl D" },
  { label: "Delete", shortcut: "Del", danger: true },
];

export default function ContextMenuStory() {
  const [at, setAt] = createSignal<{ x: number; y: number } | null>(null);
  const [picked, setPicked] = createSignal("—");
  return (
    <>
      <Row caption={`right-click the viewport (try near the corners) · picked: ${picked()}`} align="start">
        <div
          onContextMenu={(e) => {
            e.preventDefault();
            const r = e.currentTarget.getBoundingClientRect();
            setAt({ x: e.clientX - r.left, y: e.clientY - r.top });
          }}
          style={{
            position: "relative",
            width: "560px",
            height: "280px",
            background: "var(--well-deep)",
            border: "1px solid var(--edge-hard)",
            "border-radius": "var(--radius)",
            overflow: "hidden",
            color: "var(--ink-dim)",
            "font-size": "11px",
            display: "flex",
            "align-items": "center",
            "justify-content": "center",
          }}
        >
          viewport
          {at() ? (
            <ContextMenu x={at()?.x ?? 0} y={at()?.y ?? 0} items={ITEMS} onSelect={setPicked} onClose={() => setAt(null)} />
          ) : null}
        </div>
      </Row>
      <Row caption="opened at the bottom-right corner · flips up and left" align="start">
        <div style={{ position: "relative", width: "360px", height: "220px", background: "var(--well-deep)", border: "1px solid var(--edge-hard)" }}>
          <ContextMenu x={340} y={200} items={ITEMS} bounds={{ width: 360, height: 220 }} />
        </div>
      </Row>
    </>
  );
}
