import { Key, type KeyTone } from "@aeolun/forge-solid";
import { For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["keys/Key"];

const TONES: KeyTone[] = ["default", "accent", "danger", "ghost", "sunken", "latch"];

export default function KeyStory() {
  return (
    <>
      <For each={TONES}>
        {(tone) => (
          <Row caption={tone}>
            <Key tone={tone} onClick={() => {}}>
              Up
            </Key>
            <Key tone={tone} held onClick={() => {}}>
              Held
            </Key>
            <Key tone={tone} disabled onClick={() => {}}>
              Disabled
            </Key>
            <Key tone={tone} hollow onClick={() => {}}>
              Hollow
            </Key>
          </Row>
        )}
      </For>
      <Row caption="sizes · mono · focus ring">
        <Key size={24} onClick={() => {}}>
          A
        </Key>
        <Key size={18} fontSize={10} onClick={() => {}}>
          B
        </Key>
        <Key mono onClick={() => {}}>
          0x1F
        </Key>
        <Key ring onClick={() => {}}>
          Focused
        </Key>
        <Key travel={4} radius={6} onClick={() => {}}>
          Deep travel
        </Key>
      </Row>
      <Row caption="block">
        <div style={{ width: "220px" }}>
          <Key block onClick={() => {}}>
            Full width
          </Key>
        </div>
      </Row>
    </>
  );
}
