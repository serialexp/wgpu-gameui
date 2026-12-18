import { Button, Checkbox, Sheet, TextField } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";

export const claims = ["layout/Sheet"];

export default function SheetStory() {
  const [keep, setKeep] = createSignal(true);
  const [sent, setSent] = createSignal(0);
  const go = () => setSent((n) => n + 1);
  return (
    <div style={{ height: "380px", display: "grid", "grid-template-columns": "1fr 1fr" }}>
      <Sheet
        center
        title="Sign in to Forge"
        description="Use your studio account to open shared levels."
        onSubmit={go}
        meta={<a href="#forgot">Forgot password?</a>}
        actions={
          <Button variant="primary" onClick={go}>
            {sent() ? "Signing in…" : "Sign in"}
          </Button>
        }
      >
        <TextField label="Email" placeholder="you@studio.dev" />
        <TextField label="Password" placeholder="••••••••" />
        <Checkbox label="Keep me signed in" checked={keep()} onChange={setKeep} />
      </Sheet>
      <div style={{ "border-left": "1px solid var(--rule)" }}>
        <Sheet
          center
          width={280}
          tone="info"
          title="No project open"
          description="Open a .forge project or start from a template."
          actions={
            <>
              <Button>Open…</Button>
              <Button variant="primary">New project</Button>
            </>
          }
        />
      </div>
    </div>
  );
}
