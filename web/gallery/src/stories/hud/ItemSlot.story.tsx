import { ItemSlot, type ItemSlotItem } from "@aeolun/forge-solid";
import { createSignal, For } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["hud/ItemSlot"];

const ITEMS: (ItemSlotItem | null)[] = [
  { name: "Hand axe", icon: "axe" },
  { name: "Planks", short: "PLNK", count: 24 },
  { name: "Bread", icon: "bread", count: 6 },
  null,
  { name: "Linen tunic", icon: "t-shirt" },
  null,
];
const SLOTS = ["Main", "Bag", "Bag", "Bag", "Torso", "Head"];
const LOCKED: ItemSlotItem = { name: "Locked", icon: "lock" };
const STONE: ItemSlotItem = { name: "Stone", count: 12500 };
const ROPE: ItemSlotItem = { name: "Hemp rope", count: 3 };

export default function ItemSlotStory() {
  const [sel, setSel] = createSignal(1);
  return (
    <>
      <Row caption="Empty (name or glyph), filled (icon or abbreviation), count, selected, disabled">
        <For each={ITEMS}>
          {(it, i) => (
            <ItemSlot
              item={it}
              slot={SLOTS[i()]}
              slotIcon={i() === 5 ? "hard-hat" : undefined}
              selected={sel() === i()}
              onClick={() => setSel(i())}
            />
          )}
        </For>
        <ItemSlot item={LOCKED} disabled />
      </Row>
      <Row caption="Sizes · thousands collapse to k">
        <ItemSlot item={ROPE} size={28} />
        <ItemSlot item={ROPE} />
        <ItemSlot item={STONE} size={56} />
        <ItemSlot slot="Ring" size={56} />
      </Row>
    </>
  );
}
