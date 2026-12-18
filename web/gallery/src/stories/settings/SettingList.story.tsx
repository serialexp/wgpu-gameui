import {
  EmptyState,
  Key,
  SettingField,
  SettingList,
  type SettingListItem,
  SettingSection,
  SettingStatus,
  SettingsPanel,
  type SettingsTab,
  type StatusDotTone,
  TextField,
} from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["settings/SettingList", "settings/SettingSection", "settings/SettingField", "settings/SettingStatus"];

const SEED: SettingListItem[] = [
  { id: "s1", label: "Work", url: "wss://notify.example.dev/ws", on: true, state: "ok", detail: "connected · 2 calendar feeds" },
  { id: "s2", label: "Home NAS", url: "ws://nas.local:9876/ws", on: true, state: "error", detail: "Connection refused · retry in 16 s" },
  { id: "s3", label: "Staging", url: "wss://staging.example.dev/ws", on: false, state: "off", detail: "Switched off." },
];
const WORD: Record<string, string> = { ok: "connected", error: "down", waiting: "connecting", off: "off" };

export default function SettingListStory() {
  const [list, setList] = createSignal(SEED);
  const [edit, setEdit] = createSignal<string | null>("s2");
  const [values, setValues] = createSignal<Record<string, unknown>>({ "app.name": "laptop" });
  let n = 0;
  const upd = (id: string, p: Partial<SettingListItem>) => setList((l) => l.map((x) => (x.id === id ? { ...x, ...p } : x)));
  const move = (from: number, to: number) =>
    setList((l) => {
      const c = l.slice();
      const [m] = c.splice(from, 1);
      c.splice(to, 0, m);
      return c;
    });
  const add = () => {
    const id = `new${++n}`;
    setList((l) => l.concat([{ id, label: "", url: "", on: true, state: "waiting", detail: "", isNew: true }]));
    setEdit(id);
  };
  const down = () => list().filter((s) => s.on && s.state === "error").length;
  const body = (
    <SettingSection
      title="Servers"
      count={list().length}
      description="Every server's notifications arrive here. Exclusive notifications resolve on the first client that acts."
      action={
        <Key tone="ghost" pad="0 8px" fontSize={10.5} faceStyle={{ height: "18px" }} onClick={add}>
          Add Server
        </Key>
      }
    >
      <SettingList
        items={list()}
        editing={edit()}
        onEdit={setEdit}
        onDone={(id) => {
          upd(id, { isNew: false });
          setEdit(null);
        }}
        onToggle={(id, on) => upd(id, { on, state: on ? "waiting" : "off", detail: on ? "connecting…" : "Switched off." })}
        onReorder={move}
        onRemove={(id) => {
          setList((l) => l.filter((x) => x.id !== id));
          setEdit(null);
        }}
        editTitle={(s) => (s.isNew ? "new server" : "editing")}
        removeLabel={(s) => (s.isNew ? "Discard" : "Remove")}
        renderRow={(s) => (
          <>
            <span style={{ "font-size": "11px", color: "var(--ink-row)", "text-shadow": "var(--carve)" }}>{s.label || "Untitled"}</span>
            <span
              style={{
                "font-family": "var(--font-mono)",
                "font-size": "var(--text-dense)",
                color: "var(--ink-row)",
                overflow: "hidden",
                "text-overflow": "ellipsis",
                "white-space": "nowrap",
              }}
            >
              {s.url || "no address"}
            </span>
            <SettingStatus tone={s.state as StatusDotTone} label={WORD[s.state]} detail={s.detail} />
          </>
        )}
        renderEditor={(s) => (
          <>
            <SettingField label="Label">
              <TextField value={s.label} onChange={(v) => upd(s.id, { label: v })} placeholder="Work" />
            </SettingField>
            <SettingField
              label="Address"
              hint="ws:// or wss://, ending in /ws."
              error={s.url && !/^wss?:\/\//.test(s.url) ? "Address must start with ws:// or wss://." : undefined}
            >
              <TextField mono value={s.url} onChange={(v) => upd(s.id, { url: v })} placeholder="wss://host:9876/ws" />
            </SettingField>
            <SettingField label="Status">
              <SettingStatus tone={s.state as StatusDotTone} label={WORD[s.state]} detail={s.detail} />
            </SettingField>
          </>
        )}
        empty={
          <EmptyState glyph="plugs" title="No servers" hint="Local notifications still arrive on port 9876." action="Add Server" onAction={add} />
        }
      />
    </SettingSection>
  );
  const schema: SettingsTab[] = [
    {
      id: "app",
      label: "Notifications",
      pages: [
        {
          id: "servers",
          label: "Servers",
          glyph: "plugs-connected",
          get badge() {
            return down() ? `${down()} down` : null;
          },
          badgeTone: "danger",
          content: body,
          keywords: ["websocket", "connection"],
          search: (q) => {
            const c = list().filter((s) => `${s.label} ${s.url}`.toLowerCase().includes(q)).length;
            return c
              ? {
                  count: c,
                  content: (
                    <div style={{ "padding-top": "6px", "font-size": "10.5px", color: "var(--ink-muted)" }}>
                      {c} server{c > 1 ? "s" : ""} match — open the page to edit.
                    </div>
                  ),
                }
              : null;
          },
        },
        {
          id: "general",
          label: "General",
          glyph: "gear",
          sections: [
            {
              title: "Identity",
              settings: [
                {
                  key: "app.name",
                  label: "Name",
                  type: "text",
                  default: "",
                  placeholder: "this machine",
                  description: "Shown as “Resolved by …” on exclusive notifications.",
                },
              ],
            },
          ],
        },
      ],
    },
  ];
  return (
    <Row caption="a custom page: SettingSection + SettingList (drag ⠿ to reorder, edit in place) + SettingField + SettingStatus" align="start">
      <SettingsPanel
        schema={schema}
        values={values()}
        onChange={(k, v) => setValues((p) => ({ ...p, [k]: v }))}
        onClose={() => {}}
        file="~/.config/notifier/config.json"
        width={664}
        height={500}
      />
    </Row>
  );
}
