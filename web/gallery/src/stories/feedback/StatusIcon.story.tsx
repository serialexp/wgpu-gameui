import { StatusIcon, type StatusTone } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["feedback/StatusIcon"];

const TONES: StatusTone[] = ["info", "ok", "warn", "error"];
const ROWS: [StatusTone, string][] = [
  ["warn", "3 textures missing"],
  ["error", "Build failed · navmesh"],
  ["ok", "Lighting baked"],
];

export default function StatusIconStory() {
  return (
    <>
      <Row caption="tones · 22px">
        <For each={TONES}>
          {(t) => (
            <span style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "6px" }}>
              <StatusIcon tone={t} />
              <span style={{ "font-family": "var(--font-mono)", "font-size": "9px", color: "var(--ink-dim)" }}>{t}</span>
            </span>
          )}
        </For>
      </Row>
      <Row caption="inline in rows · 14px">
        <div
          style={{
            width: "260px",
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
            {([t, l]) => (
              <div style={{ display: "flex", "align-items": "center", gap: "7px", height: "22px", padding: "0 8px" }}>
                <StatusIcon tone={t} size={14} />
                <span style={{ "font-size": "var(--text-menu)", color: "var(--ink-muted)" }}>{l}</span>
              </div>
            )}
          </For>
        </div>
      </Row>
    </>
  );
}
