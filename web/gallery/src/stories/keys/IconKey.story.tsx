import { IconKey } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/IconKey"];

export default function IconKeyStory() {
  return (
    <>
      <Row caption="24 toolbar · 18 status · 17 header">
        <IconKey glyph="⌗" title="Grid" onClick={() => {}} />
        <IconKey glyph="☀" tone="latch" held title="Sun" onClick={() => {}} />
        <IconKey glyph="◧" size={18} title="Split" onClick={() => {}} />
        <IconKey glyph="×" size={17} tone="ghost" title="Close" onClick={() => {}} />
      </Row>
      <Row caption="Phosphor glyphs">
        <IconKey glyph="play" title="Play" onClick={() => {}} />
        <IconKey glyph="eye:fill" tone="latch" held title="Visible" onClick={() => {}} />
        <IconKey glyph="trash" tone="danger" title="Delete" onClick={() => {}} />
        <IconKey glyph="gear" disabled title="Settings" onClick={() => {}} />
      </Row>
    </>
  );
}
