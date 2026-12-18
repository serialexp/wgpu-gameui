import { AppBar, StatusDot } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/AppBar"];

export default function AppBarStory() {
  const [taps, setTaps] = createSignal(0);
  return (
    <>
      <Row caption="title · subtitle · status · accent action" align="start">
        <Strip>
          <AppBar
            title="Sessions"
            subtitle={`studio-mbp · 3 running${taps() ? ` · ${taps()} new` : ""}`}
            status={<StatusDot tone="ok" title="Connected" />}
            leading={[{ id: "m", glyph: "list", label: "Menu" }]}
            trailing={[
              { id: "n", glyph: "plus", label: "New session", tone: "accent", onClick: () => setTaps(taps() + 1) },
            ]}
          />
        </Strip>
        <Strip width={280}>
          <AppBar
            title="Fix gizmo snapping"
            status={<StatusDot tone="waiting" title="Waiting for input" />}
            leading={[{ id: "b", glyph: "caret-left", label: "Back" }]}
            trailing={[
              { id: "s", glyph: "stop:fill", label: "Stop", tone: "danger" },
              { id: "o", glyph: "dots-three", label: "More", dot: <StatusDot tone="waiting" size={6} /> },
            ]}
          />
        </Strip>
      </Row>
      <Row caption="safeTop inset · held cell" align="start">
        <Strip>
          <AppBar
            safeTop={20}
            title="Usage"
            leading={[{ id: "f", glyph: "funnel-simple", label: "Filter", held: true }]}
            trailing={[{ id: "q", glyph: "magnifying-glass", label: "Search" }]}
          />
        </Strip>
      </Row>
    </>
  );
}
