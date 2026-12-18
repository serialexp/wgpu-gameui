import { ListSection, QuotaRow } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/QuotaRow"];

export default function QuotaRowStory() {
  return (
    <Row caption="on pace · ahead of pace (warn) · 80% · 95% (danger)" align="start">
      <Strip>
        <ListSection variant="caption" title="Claude · plus plan">
          <QuotaRow label="5-hour window" used={0.32} pace={0.4} caption="resets in 2h 51m" />
          <QuotaRow label="Weekly" used={0.61} pace={0.3} caption="resets in 4d 2h" />
          <QuotaRow label="Weekly · Opus" used={0.84} pace={0.9} caption="resets in 1d 13h" />
          <QuotaRow
            label="Monthly tokens"
            used={0.97}
            caption="resets Jan 1"
            format={(v) => `${Math.round(v * 2000)}k / 2M`}
          />
        </ListSection>
      </Strip>
    </Row>
  );
}
