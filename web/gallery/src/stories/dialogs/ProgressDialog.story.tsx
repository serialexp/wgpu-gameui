import { ProgressDialog, type ProgressState, type ProgressStep } from "@aeolun/forge-solid";
import { createSignal, onCleanup } from "solid-js";
import { Row } from "../../storyKit.tsx";
import { Stage, Stages } from "./Stage.tsx";

export const claims = ["dialogs/ProgressDialog"];

// Every specimen mounts without focus (autoFocus false), as upstream's card does.

interface Run {
  state: ProgressState;
  steps: ProgressStep[];
  t0: number;
  end?: number;
}

const PLAN = [
  { id: "scan", label: "Scan scene", total: 0 },
  { id: "mesh", label: "Cook meshes", total: 42 },
  { id: "tex", label: "Compress textures", total: 128 },
  { id: "nav", label: "Build navmesh", total: 16 },
  { id: "pak", label: "Write package", total: 0 },
];
const SYNC = [
  { id: "scan", label: "Scanning files", total: 39888 },
  { id: "hash", label: "Hashing changed files", total: 2343 },
  { id: "up", label: "Uploading", total: 186 },
];

/** A looping sim: steps every `ms`, restarts ~1.5 s after it finishes. */
function createLoop<T extends { state: ProgressState; end?: number }>(make: () => T, step: (x: T) => T, ms: number) {
  const [v, setV] = createSignal<T>(make());
  const id = setInterval(
    () => setV((x) => (x.state === "done" ? (Date.now() - (x.end ?? 0) > 1500 ? make() : x) : step(x))),
    ms,
  );
  onCleanup(() => clearInterval(id));
  return [v, setV] as const;
}

function BarsDemo() {
  const make = (): Run => ({
    state: "running",
    t0: Date.now(),
    steps: SYNC.map((x, i) => ({ ...x, state: i ? "pending" : "running", count: 0 })),
  });
  const [v, setV] = createLoop(
    make,
    (x) => {
      const steps = x.steps.map((s) => ({ ...s }));
      const i = steps.findIndex((s) => s.state === "running");
      if (i < 0) return { ...x, state: "done", end: Date.now() };
      const s = steps[i];
      const total = s.total ?? 0;
      s.count = Math.min(total, (s.count ?? 0) + Math.ceil(total / (14 + Math.random() * 6)));
      if (s.count >= total) {
        s.state = "done";
        if (steps[i + 1]) steps[i + 1].state = "running";
        else return { ...x, steps, state: "done", end: Date.now() };
      }
      return { ...x, steps };
    },
    180,
  );
  return (
    <ProgressDialog
      inline
      autoFocus={false}
      width={300}
      layout="bars"
      title="Syncing project"
      state={v().state}
      steps={v().steps}
      startedAt={v().t0}
      summary="Synced · 186 files uploaded"
      onCancel={() => setV((x) => ({ ...x, state: "done", end: Date.now() }))}
      onBackground={() => {}}
      onClose={() => setV(make())}
    />
  );
}

function SingleDemo() {
  const make = () => ({ state: "running" as ProgressState, t0: Date.now(), n: 0, end: undefined as number | undefined });
  const [v, setV] = createLoop(
    make,
    (x) => {
      const n = Math.min(412, x.n + 7 + Math.round(Math.random() * 9));
      return n >= 412 ? { ...x, n, state: "done", end: Date.now() } : { ...x, n };
    },
    160,
  );
  return (
    <ProgressDialog
      inline
      autoFocus={false}
      width={300}
      title="Reimporting textures"
      state={v().state}
      progress={v().n / 412}
      status={`rock_cliff_${String(v().n).padStart(3, "0")}.png · ${v().n} / 412`}
      startedAt={v().t0}
      eta={v().state === "running" ? Math.round((412 - v().n) / 70) : undefined}
      summary="412 textures reimported"
      onCancel={() => setV((x) => ({ ...x, state: "done", end: Date.now() }))}
      onBackground={() => {}}
      onClose={() => setV(make())}
    />
  );
}

const fresh = (): ProgressStep[] => PLAN.map((p) => ({ ...p, state: "pending", count: 0 }));

function LiveDemo() {
  const start = () => ({
    state: "running" as ProgressState,
    steps: fresh(),
    t0: Date.now(),
    log: ["forge build Level_01 --target=pc"],
  });
  const [run, setRun] = createSignal(start());
  const [hidden, setHidden] = createSignal<string | null>(null);
  const started = new Map<string, number>();
  const id = setInterval(() => {
    const r = run();
    if (r.state !== "running" && r.state !== "cancelling") return;
    const steps = r.steps.map((s) => ({ ...s }));
    let i = steps.findIndex((s) => s.state === "running");
    if (r.state === "cancelling") {
      if (i >= 0) steps[i].state = "skipped";
      for (const s of steps) if (s.state === "pending") s.state = "skipped";
      setRun({ ...r, state: "cancelled", steps, log: r.log.concat(["cancelled by user"]) });
      return;
    }
    if (i < 0) {
      i = steps.findIndex((s) => s.state === "pending");
      if (i < 0) {
        setRun({ ...r, state: "done" });
        return;
      }
      steps[i].state = "running";
      started.set(steps[i].id, Date.now());
      setRun({ ...r, steps, log: r.log.concat([`» ${steps[i].label.toLowerCase()}`]) });
      return;
    }
    const s = steps[i];
    const total = s.total ?? 0;
    if (total) s.count = Math.min(total, (s.count ?? 0) + Math.ceil(total / 9));
    const line = total ? `${s.id}: ${s.count}/${total}` : `${s.id}: ok`;
    if (!total || (s.count ?? 0) >= total) {
      s.state = s.id === "tex" ? "warn" : "done";
      s.ms = Date.now() - (started.get(s.id) ?? Date.now());
      if (s.id === "tex") s.detail = "3 textures over 2048 px were downscaled (rock_cliff_d, sky_hdri, water_n)";
    }
    setRun({ ...r, steps, log: r.log.concat([line]) });
  }, 260);
  onCleanup(() => clearInterval(id));
  const restart = () => {
    setHidden(null);
    setRun(start());
  };
  const left = () => {
    const r = run();
    return r.state === "running"
      ? Math.max(
          0,
          Math.round((PLAN.length - r.steps.filter((s) => s.state !== "pending" && s.state !== "running").length) * 2.4),
        )
      : undefined;
  };
  return (
    <Stage name="Live · cancel / background" height={440} closed={!!hidden()} msg={hidden() ?? ""} onReopen={restart}>
      <ProgressDialog
        inline
        autoFocus={false}
        width={300}
        title="Building Level_01"
        state={run().state}
        steps={run().steps}
        startedAt={run().t0}
        eta={left()}
        log={run().log}
        onCancel={() => setRun({ ...run(), state: "cancelling" })}
        onBackground={() => setHidden("→ running in background")}
        onClose={() => setHidden(run().state === "done" ? "→ closed after build" : "→ closed")}
        onRetry={restart}
        onShowLog={() => setHidden("→ console")}
      />
    </Stage>
  );
}

const FAIL: ProgressStep[] = [
  { id: "a", label: "Import 24 sprites", state: "done", ms: 840 },
  { id: "b", label: "Slice sheets", state: "done", ms: 312 },
  {
    id: "c",
    label: "Pack atlas",
    state: "error",
    ms: 96,
    detail: "hero_run.png: 4096×4096 exceeds the atlas limit (2048).\nProject › Sprites › Max Atlas Size, or split the sheet.",
  },
  { id: "d", label: "Write .atlas", state: "skipped" },
];
const DONE: ProgressStep[] = [
  { id: "a", label: "Gather lights", state: "done", ms: 120 },
  { id: "b", label: "Trace direct", state: "done", ms: 6400 },
  {
    id: "c",
    label: "Trace indirect",
    state: "warn",
    ms: 21800,
    detail: "Crate_Stack has overlapping UVs — lightmap may bleed",
  },
  { id: "d", label: "Denoise", state: "done", ms: 3100 },
];

export default function ProgressDialogStory() {
  const [open2, setOpen2] = createSignal(true);
  const [open3, setOpen3] = createSignal(true);
  const doneAt = Date.now() - 31.5e3;
  const failAt = Date.now() - 1.3e3;
  return (
    <Row caption="inline · Esc while running = Run in Background · log follows its tail" align="start">
      <div style={{ display: "flex", "flex-direction": "column", gap: "10px", width: "100%" }}>
        <Stages cols={2}>
          <Stage name="Bars · step i / n + item count">
            <BarsDemo />
          </Stage>
          <Stage name="Single bar · no steps">
            <SingleDemo />
          </Stage>
        </Stages>
        <Stages cols={3}>
          <LiveDemo />
          <Stage name="Done · with warnings" height={440} closed={!open2()} msg="→ closed" onReopen={() => setOpen2(true)}>
            <ProgressDialog
              inline
              autoFocus={false}
              width={300}
              title="Baking lightmaps"
              state="done"
              steps={DONE}
              startedAt={doneAt}
              log={["bake: 12 lights · 4 probes", "direct 6.4 s", "indirect 21.8 s (1 warning)", "denoise 3.1 s"]}
              onClose={() => setOpen2(false)}
              onShowLog={() => setOpen2(false)}
            />
          </Stage>
          <Stage name="Error · retry" height={440} closed={!open3()} msg="→ dismissed" onReopen={() => setOpen3(true)}>
            <ProgressDialog
              inline
              autoFocus={false}
              width={300}
              title="Importing sprites"
              state="error"
              steps={FAIL}
              startedAt={failAt}
              defaultLogOpen
              log={["import 24 files from /art/hero", "slice: 6 sheets", "pack: hero_run.png 4096×4096", "error: atlas limit 2048"]}
              onClose={() => setOpen3(false)}
              onRetry={() => setOpen3(false)}
            />
          </Stage>
        </Stages>
      </div>
    </Row>
  );
}
