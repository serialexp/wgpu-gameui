// A settings schema of `total` text settings for the scale tests: 5 tabs × 8 pages × 5 sections,
// every label "Setting <n>" (so "setting" matches them all), every third with a description.

import type { Setting } from "./SettingRow.tsx";
import type { SettingsTab } from "./SettingsPanel.tsx";

export function bigSchema(total: number): SettingsTab[] {
  const perSection = Math.max(1, Math.round(total / 200));
  let n = 0;
  return Array.from({ length: 5 }, (_, t) => ({
    id: `t${t}`,
    label: `Tab ${t}`,
    pages: Array.from({ length: 8 }, (_, p) => ({
      id: `p${p}`,
      label: `Page ${p}`,
      sections: Array.from({ length: 5 }, (_, s) => ({
        title: `Section ${s}`,
        settings: Array.from({ length: perSection }, (): Setting => {
          const i = n++;
          return {
            key: `s${i}`,
            label: `Setting ${i}`,
            type: "text",
            default: "",
            description: i % 3 === 0 ? `What setting ${i} does, in a sentence long enough to wrap.` : undefined,
          };
        }),
      })),
    })),
  }));
}
