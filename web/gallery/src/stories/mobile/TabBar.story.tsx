import { TabBar, type TabBarTab } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/TabBar"];

const TABS: TabBarTab[] = [
  { id: "sessions", label: "Sessions", glyph: "rows", badge: 2 },
  { id: "approvals", label: "Approvals", glyph: "check-circle" },
  { id: "logs", label: "Logs", glyph: "list-bullets" },
  { id: "settings", label: "Settings", glyph: "gear-six" },
];

export default function TabBarStory() {
  const [a, setA] = createSignal("sessions");
  const [b, setB] = createSignal("approvals");
  const [c, setC] = createSignal("logs");
  return (
    <>
      <Row caption="bar · 4 tabs · 3 tabs with a home-indicator inset" align="start">
        <Strip>
          <TabBar tabs={TABS} value={a()} onChange={setA} />
        </Strip>
        <Strip width={280}>
          <TabBar tabs={TABS.slice(0, 3)} value={b()} onChange={setB} safeBottom={20} />
        </Strip>
      </Row>
      <Row caption="rail" align="start">
        <div
          data-density="touch"
          style={{
            height: "320px",
            display: "flex",
            border: "1px solid var(--edge-hard)",
            "border-radius": "4px",
            overflow: "hidden",
          }}
        >
          <TabBar tabs={TABS} value={c()} onChange={setC} orientation="rail" safeTop={20} />
          <div style={{ width: "220px", background: "var(--surface-app)" }} />
        </div>
      </Row>
    </>
  );
}
