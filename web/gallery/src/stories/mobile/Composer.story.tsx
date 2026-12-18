import { Composer, Switch } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Strip } from "./Phone.tsx";

export const claims = ["mobile/Composer"];

export default function ComposerStory() {
  const [value, setValue] = createSignal("");
  const [running, setRunning] = createSignal(false);
  const [offline, setOffline] = createSignal(false);
  const [used, setUsed] = createSignal(118_000);
  const [sent, setSent] = createSignal<string[]>([]);
  const label = { display: "flex", gap: "8px", "align-items": "center", "font-size": "11px", color: "var(--ink-muted)" };
  return (
    <>
      <Row caption="running · offline">
        <span style={label}>
          <Switch on={running()} onChange={setRunning} /> running
        </span>
        <span style={label}>
          <Switch on={offline()} onChange={setOffline} /> offline
        </span>
        <span style={{ ...label, "font-family": "var(--font-mono)" }}>
          {sent().length ? `sent: ${sent()[sent().length - 1]}` : "⌘/Ctrl+Enter sends"}
        </span>
      </Row>
      <Row align="start">
        <Strip>
          <Composer
            value={value()}
            onChange={setValue}
            onSend={(v) => {
              setSent([...sent(), v]);
              setValue("");
              setUsed(Math.min(200_000, used() + 24_000));
            }}
            onStop={() => setRunning(false)}
            running={running()}
            offline={offline()}
            context={{ used: used(), max: 200_000 }}
            onContext={() => setUsed(30_000)}
            safeBottom={20}
          />
        </Strip>
      </Row>
    </>
  );
}
