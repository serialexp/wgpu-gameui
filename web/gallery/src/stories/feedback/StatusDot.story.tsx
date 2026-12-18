import { StatusDot, type StatusDotTone } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/StatusDot"];

const cap = { "font-family": "var(--font-mono)", "font-size": "9px", color: "var(--ink-dim)" } as const;
const TONES: StatusDotTone[] = ["running", "waiting", "ok", "error", "idle", "off"];
const ROWS: [StatusDotTone, string, string][] = [
  ["waiting", "Refactor tile streaming", "input"],
  ["running", "Fix gizmo snapping", "2m"],
  ["idle", "Navmesh bake notes", "1d"],
];

export default function StatusDotStory() {
  return (
    <>
      <Row caption="tones · 8px · running and waiting breathe">
        <div style={{ display: "flex", gap: "14px" }}>
          <For each={TONES}>
          {(t) => (
            <span style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "8px" }}>
              <StatusDot tone={t} size={8} title={t} />
              <span style={cap}>{t}</span>
            </span>
          )}
          </For>
        </div>
      </Row>
      <Row caption="in session rows · 7px">
        <div
          style={{
            width: "280px",
            display: "flex",
            "flex-direction": "column",
            "border-radius": "var(--radius)",
            border: "1px solid var(--edge-hard)",
            background: "var(--well-deep)",
            "box-shadow": "var(--well-inset-tall)",
            padding: "3px 0",
          }}
        >
          <For each={ROWS}>
            {([t, l, m]) => (
              <div style={{ display: "flex", "align-items": "center", gap: "8px", height: "22px", padding: "0 8px" }}>
                <StatusDot tone={t} title={t} />
                <span style={{ flex: "1", "font-size": "var(--text-menu)", color: "var(--ink-title)" }}>{l}</span>
                <span style={cap}>{m}</span>
              </div>
            )}
          </For>
        </div>
      </Row>
    </>
  );
}
