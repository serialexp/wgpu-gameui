import { Cursor, ForgeCursors } from "@aeolun/forge-solid";
import { createSignal, For, type JSX } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["cursor/Cursor"];

const CAP: JSX.CSSProperties = {
  "font-family": "var(--font-mono)",
  "font-size": "9px",
  "letter-spacing": "var(--track-caption)",
  "text-transform": "uppercase",
  color: "var(--ink-caption)",
};

export default function CursorStory() {
  const [pt, setPt] = createSignal({ x: 300, y: 70 });
  const ok = () => pt().x < 360;
  const track = (e: MouseEvent & { currentTarget: HTMLDivElement }) => {
    const r = e.currentTarget.getBoundingClientRect();
    setPt({ x: e.clientX - r.left, y: e.clientY - r.top });
  };
  const placeColour = () => (ok() ? undefined : "var(--danger-text)");
  return (
    <>
      <For each={ForgeCursors.groups}>
        {([g, names]) => (
          <Row caption={`${g} · hover a tile for the real pointer; the dot is the hotspot`} align="start">
            <div
              style={{
                width: "760px",
                display: "grid",
                "grid-template-columns": "repeat(auto-fill, minmax(84px, 1fr))",
                gap: "6px",
              }}
            >
              <For each={names}>
                {(n) => {
                  const [hx, hy] = ForgeCursors.hotspot(n);
                  return (
                    <div
                      style={{
                        cursor: ForgeCursors.css(n),
                        display: "flex",
                        "flex-direction": "column",
                        "align-items": "center",
                        gap: "4px",
                        padding: "8px 4px 6px",
                        "border-radius": "var(--radius-panel)",
                        background: "var(--surface-card)",
                        border: "1px solid rgba(0,0,0,0.6)",
                        "box-shadow": "inset 0 1px 0 var(--edge-light)",
                      }}
                    >
                      <div
                        style={{
                          position: "relative",
                          width: "48px",
                          height: "48px",
                          background: "radial-gradient(circle at 50% 40%, #2c5a66, #0c1c23 80%)",
                          "border-radius": "3px",
                        }}
                      >
                        <img src={ForgeCursors.url(n)} width="48" height="48" alt="" style={{ display: "block" }} />
                        <span
                          style={{
                            position: "absolute",
                            left: `${hx * 1.5 - 1.5}px`,
                            top: `${hy * 1.5 - 1.5}px`,
                            width: "3px",
                            height: "3px",
                            "border-radius": "50%",
                            background: "var(--accent-tick)",
                            "box-shadow": "0 0 0 1px #000",
                          }}
                        />
                      </div>
                      <span style={{ "font-family": "var(--font-mono)", "font-size": "10px", color: "var(--ink-2)" }}>{n}</span>
                    </div>
                  );
                }}
              </For>
            </div>
          </Row>
        )}
      </For>
      <Row caption="Drawn cursors · move over the field — the placement chip flips past the road" align="start">
        <div style={{ display: "flex", "flex-direction": "column", gap: "6px" }}>
          <span style={CAP}>remote players · placement feedback</span>
          <div
            onMouseMove={track}
            style={{
              position: "relative",
              width: "760px",
              height: "130px",
              overflow: "hidden",
              "border-radius": "var(--radius-panel)",
              border: "1px solid rgba(0,0,0,0.7)",
              background: "var(--surface-viewport)",
              cursor: "none",
            }}
          >
            <div
              style={{
                position: "absolute",
                left: "360px",
                top: "0",
                bottom: "0",
                width: "26px",
                background: "rgba(0,0,0,0.28)",
                "border-left": "1px dashed rgba(255,255,255,0.18)",
                "border-right": "1px dashed rgba(255,255,255,0.18)",
              }}
            />
            <Cursor name="default" x={80} y={34} colour="oklch(0.8 0.12 330)" label="Wren" />
            <Cursor name="grabbing" x={540} y={82} colour="oklch(0.82 0.12 95)" label="Tomas" />
            <Cursor
              name={ok() ? "place" : "not-allowed"}
              x={pt().x}
              y={pt().y}
              colour={placeColour()}
              label={ok() ? "Cottage · −40 wood" : "Blocked by road"}
            />
          </div>
        </div>
      </Row>
    </>
  );
}
