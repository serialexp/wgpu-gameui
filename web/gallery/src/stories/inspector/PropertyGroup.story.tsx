import { PropertyGroup, PropertyRow } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["inspector/PropertyGroup"];

export default function PropertyGroupStory() {
  return (
    <Row caption="click a header to fold it · summary reads “—” when mixed" align="start">
      <div style={{ width: "240px", display: "flex", "flex-direction": "column", gap: "10px" }}>
        <PropertyGroup title="Transform" summary="3">
          <PropertyRow label="X" labelWidth={11} value={12.4} unit="m" />
          <PropertyRow label="Y" labelWidth={11} value={0} unit="m" />
        </PropertyGroup>
        <PropertyGroup title="Material" summary="—">
          <PropertyRow label="Rough" value={0} mixed />
        </PropertyGroup>
        <PropertyGroup title="Physics" summary="72 kg" defaultOpen={false}>
          <PropertyRow label="Mass" value={72} unit="kg" precision={1} />
        </PropertyGroup>
      </div>
    </Row>
  );
}
