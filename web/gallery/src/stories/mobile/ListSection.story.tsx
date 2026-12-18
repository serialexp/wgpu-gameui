import { AppBar, Icon, Key, ListRow, ListSection, StatusDot, type StatusDotTone, TabBar, Thumb } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Phone } from "./Phone.tsx";

export const claims = ["mobile/ListSection"];

type Session = [string, string, StatusDotTone | null, string?];
const PROJECTS: { id: string; older: number; s: Session[] }[] = [
  { id: "agent-ui", older: 4, s: [["Agent UI conversations not loading on mobile", "@calm-willow · Claude · Haiku", "running", "now"]] },
  { id: "darwin-cross", older: 1, s: [["Objective-C vs Swift signature comparison", "@wise-owl · Claude 2 · Opus", "waiting"]] },
  {
    id: "gothab",
    older: 4,
    s: [
      ["Gothab requirements-to-tests traceability", "@brisk-walrus · Claude 2 · Opus", null, "1h"],
      ["Gothab runner costs and customer billing", "@wise-falcon · Claude · Opus", null, "3h"],
      ["Health and Security page designs", "@brisk-ibis-2 · Claude 2 · Opus", null, "Mon"],
    ],
  },
  { id: "lune", older: 0, s: [["Lune release bundle for gothab vendoring", "@coral-raven · Claude 2 · Opus", null, "Oct 29"]] },
];

export default function ListSectionStory() {
  const [open, setOpen] = createSignal<Record<string, boolean>>({});
  return (
    <Row caption="bar sections in a scrolling list · fold rows · caption variant" align="start">
      <Phone height={560}>
        <AppBar
          title="Sessions"
          subtitle="studio-mbp · 68 sessions"
          status={<StatusDot tone="ok" title="Connected" />}
          trailing={[{ id: "n", glyph: "plus", label: "New conversation", tone: "accent" }]}
        />
        <div style={{ flex: "1", "min-height": "0", overflow: "auto" }}>
          <For each={PROJECTS}>
            {(p) => (
              <ListSection
                title={p.id}
                leading={<Thumb size={22} name={p.id} />}
                action={
                  <Key tone="ghost" size={32} title={`New conversation in ${p.id}`} onClick={() => {}}>
                    <Icon name="plus" size={16} />
                  </Key>
                }
                fold={{
                  count: p.older,
                  open: open()[p.id],
                  onToggle: () => setOpen({ ...open(), [p.id]: !open()[p.id] }),
                }}
              >
                <For each={p.s}>
                  {(r) => (
                    <ListRow
                      status={r[2] ? <StatusDot tone={r[2]} size={8} /> : null}
                      title={r[0]}
                      subtitle={r[1]}
                      meta={r[2] === "waiting" ? "needs you" : r[3]}
                      metaTone={r[2] === "waiting" ? "warn" : undefined}
                      onClick={() => {}}
                    />
                  )}
                </For>
              </ListSection>
            )}
          </For>
          <ListSection variant="caption" title="Resume" caption="recorded" count={7}>
            <ListRow leading="record" title="Recorded conversations" meta="7" trailing="chevron" onClick={() => {}} />
          </ListSection>
        </div>
        <TabBar
          safeBottom={20}
          value="s"
          tabs={[
            { id: "s", label: "Sessions", glyph: "rows" },
            { id: "u", label: "Usage", glyph: "gauge" },
            { id: "g", label: "Settings", glyph: "gear-six" },
          ]}
        />
      </Phone>
    </Row>
  );
}
