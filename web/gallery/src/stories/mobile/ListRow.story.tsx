import { Badge, ListRow, StatusDot, Thumb } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/ListRow"];

export default function ListRowStory() {
  const [pick, setPick] = createSignal("opus");
  return (
    <Row caption="status column · subtitle · meta tones · trailing · selected · disabled" align="start">
      <Strip>
        <ListRow
          status={<StatusDot tone="running" size={8} />}
          title="Agent UI conversations not loading on mobile"
          subtitle="@calm-willow · Claude · Haiku"
          meta="now"
          onClick={() => {}}
        />
        <ListRow
          status={<StatusDot tone="waiting" size={8} />}
          title="Objective-C vs Swift signature comparison"
          subtitle="@wise-owl · Claude 2 · Opus"
          meta="needs you"
          metaTone="warn"
          onClick={() => {}}
        />
        <ListRow status={null} title="Gothab runner costs" subtitle="@wise-falcon · Claude · Opus" meta="3h" onClick={() => {}} />
        <ListRow leading={<Thumb size={22} name="gothab" />} title="gothab" meta="Change" trailing="chevron" onClick={() => {}} />
        <ListRow
          leading={<Thumb size={14} color="oklch(0.66 0.11 22)" />}
          title="Claude · Opus"
          badge={<Badge>default</Badge>}
          trailing={pick() === "opus" ? "check" : null}
          selected={pick() === "opus"}
          onClick={() => setPick("opus")}
        />
        <ListRow
          leading={<Thumb size={14} color="oklch(0.66 0.11 230)" />}
          title="Gothab · Luna"
          meta="gpt-6-luna"
          metaTone="accent"
          trailing={pick() === "luna" ? "check" : null}
          selected={pick() === "luna"}
          onClick={() => setPick("luna")}
        />
        <ListRow leading="folder-open" title="Browse…" trailing="chevron" disabled onClick={() => {}} />
      </Strip>
    </Row>
  );
}
