// Port of components/dialogs/ProgressDialog.jsx (Forge DS snapshot 1797569150-6948).
//
// Long task in a modal: overall bar, step list, raw log on demand. The app runs the task and feeds state.
// state: running → (cancelling →) done | error | cancelled. Esc while running = Run in Background (never Cancel).
// steps = [{ id, label, state: "pending"|"running"|"done"|"warn"|"error"|"skipped", count?, total?, ms?, detail? }]
//
// Deviation: the log grows by appending. Upstream sets the whole joined log as the <pre>'s text on
// every render, so a build streaming one line at a time rewrites its whole history per line
// (quadratic over the run). Here a log that grew past the lines already shown appends one block
// holding the new lines (a block, not a text node: the browser then lays out only the new block,
// where more text in one block re-lays out the whole history); anything else (a shorter or
// replaced log) rewrites it. A log written whole is cut into blocks of LOG_BLOCK lines, and every
// block is `content-visibility: auto`, so the browser lays out and paints only the blocks in view
// (the text stays in the document for selection and find-in-page): opening a 10 000-line log
// costs a screenful. And the log follows its tail when it was at the tail before the new lines
// arrived, so it opens at the tail and a burst of lines doesn't drop it off (upstream measured
// after adding them, within 40px); whether it was is kept from its scroll events, and the scroll
// to the tail waits for the next animation frame (before it paints), so a burst of appends lays
// the log out once instead of once per line.

import { createEffect, createMemo, createSignal, For, type JSX, mergeProps, onCleanup, Show, untrack } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import type { StatusTone } from "../feedback/StatusIcon.tsx";
import { Spinner } from "../feedback/Spinner.tsx";
import { StatusIcon } from "../feedback/StatusIcon.tsx";
import { ProgressBar } from "../forms/ProgressBar.tsx";
import { Button } from "../keys/Button.tsx";
import { Modal } from "../layout/Modal.tsx";

export interface ProgressStep {
  id: string;
  label: string;
  state: "pending" | "running" | "done" | "warn" | "error" | "skipped";
  /** Running step: items done / total — feeds the bar and the "34 / 128" readout. */
  count?: number;
  total?: number;
  /** Finished step: how long it took. */
  ms?: number;
  /** Shown under warn / error steps (selectable mono). */
  detail?: string;
}

export type ProgressState = "running" | "cancelling" | "done" | "error" | "cancelled";

/** Modal for long tasks (build, bake, import): overall bar, step list, elapsed / ETA, collapsible log, cancel or background. */
export interface ProgressDialogProps {
  open?: boolean;
  title: JSX.Element;
  state?: ProgressState;
  steps?: ProgressStep[];
  /** 0–1 overall. Omit to derive from steps; null = indeterminate. */
  progress?: number | null;
  /** Status line while running. Defaults to the running step + count. */
  status?: string;
  /** Elapsed clock starts here (ms or Date). */
  startedAt?: number | Date;
  /** Seconds left, if the app can estimate it. */
  eta?: number;
  /** Raw output lines; the Log disclosure follows the tail. */
  log?: string[];
  /** Read once. */
  defaultLogOpen?: boolean;
  /** Status line when done. */
  summary?: string;
  /** Running: Cancel key. Switch state to "cancelling" until the task stops. */
  onCancel?: () => void;
  /** Running: "Run in Background" key and Esc. Omit and Esc does nothing while running. */
  onBackground?: () => void;
  onClose?: () => void;
  /** error / cancelled: primary key becomes Retry. */
  onRetry?: () => void;
  /** Finished: ghost "Open Log" key (e.g. jump to Console). */
  onShowLog?: () => void;
  closeLabel?: string;
  /** "list" (default): step list with marks and durations. "bars": two bars — overall "Step i / n", then the current step with its own count — no list; warn/error details still show. No steps at all = one bar + status. */
  layout?: "list" | "bars";
  /** px cap for the steps + log region, which scrolls past it — title, bar and keys always stay visible. Default 220. */
  maxBody?: number;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

const clock = (s: number) => {
  const r = Math.max(0, Math.round(s));
  return `${Math.floor(r / 60)}:${String(r % 60).padStart(2, "0")}`;
};
const num = (n: number | undefined) => Number(n || 0).toLocaleString("en-US");
const dur = (ms: number | undefined) =>
  ms == null ? "" : ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(ms < 10000 ? 1 : 0)} s`;

function Mark(props: { state: ProgressStep["state"] }): JSX.Element {
  const box: SxStyle = {
    width: "14px",
    height: "14px",
    flex: "none",
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
  };
  const tone = (): StatusTone | null =>
    props.state === "done" ? "ok" : props.state === "warn" ? "warn" : props.state === "error" ? "error" : null;
  return (
    <Show
      when={props.state === "running"}
      fallback={
        <Show
          when={tone()}
          fallback={
            <span
              style={sx({
                ...box,
                fontSize: props.state === "skipped" ? "10px" : "8px",
                color: "var(--ink-disabled-glyph)",
              })}
            >
              {props.state === "skipped" ? "–" : "○"}
            </span>
          }
        >
          {(t) => (
            <span style={sx(box)}>
              <StatusIcon tone={t()} size={14} />
            </span>
          )}
        </Show>
      }
    >
      <span style={sx(box)}>
        <Spinner size={12} />
      </span>
    </Show>
  );
}

/** Lines per block of a log written whole (see the deviation above). */
export const LOG_BLOCK = 500;
/** A log line's height: 10px type at line-height 1.5. Off-screen blocks are sized by it until laid out. */
const LOG_LINE = 15;

/** Blocks of log lines, LOG_BLOCK at most each, laid out only when in view. */
function logBlocks(lines: string[]): HTMLSpanElement[] {
  const out: HTMLSpanElement[] = [];
  for (let i = 0; i < lines.length; i += LOG_BLOCK) {
    const part = lines.slice(i, i + LOG_BLOCK);
    const b = document.createElement("span");
    b.style.display = "block";
    b.style.setProperty("content-visibility", "auto");
    b.style.setProperty("contain-intrinsic-block-size", `auto ${part.length * LOG_LINE}px`);
    b.textContent = part.join("\n");
    out.push(b);
  }
  return out;
}

/** The log <pre>: appends what was added since the last render (see the deviation above). */
function LogText(props: { lines: string[] }): JSX.Element {
  let pre: HTMLPreElement | undefined;
  let count = 0;
  let first: string | undefined;
  let last: string | undefined;
  let follow = true;
  let frame = 0;
  const stick = () => {
    frame = 0;
    if (pre && follow) pre.scrollTop = pre.scrollHeight;
  };
  const onScroll = () => {
    // A scroll to the tail is due this frame: a scroll event from before it must not stop following.
    if (!pre || frame) return;
    follow = pre.scrollHeight - pre.scrollTop - pre.clientHeight < 40;
  };
  createEffect(() => {
    const lines = props.lines;
    if (!pre) return;
    const grew = count > 0 && lines.length > count && lines[0] === first && lines[count - 1] === last;
    if (grew) pre.append(...logBlocks(lines.slice(count)));
    else if (lines.length !== count || lines[0] !== first || lines[count - 1] !== last) pre.replaceChildren(...logBlocks(lines));
    count = lines.length;
    first = lines[0];
    last = lines[count - 1];
    if (follow && !frame) frame = requestAnimationFrame(stick);
  });
  onCleanup(() => cancelAnimationFrame(frame));
  return (
    <pre
      ref={pre}
      onScroll={onScroll}
      style={sx({
        margin: 0,
        padding: "6px 8px",
        height: "96px",
        overflow: "auto",
        scrollbarWidth: "thin",
        borderRadius: "var(--radius)",
        background: "var(--well-deep)",
        border: "1px solid var(--edge-hard)",
        boxShadow: "var(--well-inset-tall)",
        fontFamily: "var(--font-mono)",
        fontSize: "10px",
        lineHeight: 1.5,
        color: "var(--ink-muted)",
        whiteSpace: "pre-wrap",
        wordBreak: "break-word",
        userSelect: "text",
      })}
    />
  );
}

export function ProgressDialog(rawProps: ProgressDialogProps): JSX.Element {
  const props = mergeProps(
    {
      open: true,
      state: "running" as ProgressState,
      steps: [] as ProgressStep[],
      log: [] as string[],
      closeLabel: "Close",
      width: 400,
      maxBody: 220,
      layout: "list" as const,
    },
    rawProps,
  );
  const [logOpen, setLogOpen] = createSignal(untrack(() => props.defaultLogOpen) ?? false);
  const [tick, setTick] = createSignal(0);
  const live = () => props.state === "running" || props.state === "cancelling";
  createEffect(() => {
    if (!live() || !props.startedAt) return;
    const id = setInterval(() => setTick((t) => t + 1), 1000);
    onCleanup(() => clearInterval(id));
  });

  // One read of each array prop per change: a caller writing `steps={run().steps.map(…)}` hands
  // Solid a getter that builds a new array on every read, and the step lookups below compare by
  // identity (indexOf) and key the step list's rows.
  const steps = createMemo(() => props.steps);
  const log = createMemo(() => props.log);
  const cur = () => steps().find((s) => s.state === "running");
  // Between steps nothing is running for a tick — name the step that's about to start, not "Working…".
  const near = () => cur() || steps().find((s) => s.state === "pending");
  const frac = (): number | null => {
    if (props.progress !== undefined) return props.progress;
    const all = steps();
    if (!all.length) return null;
    const done = all.filter((s) => s.state === "done" || s.state === "warn" || s.state === "skipped").length;
    const c = cur();
    return (done + (c?.total ? (c.count || 0) / c.total : 0)) / all.length;
  };
  const warns = () => steps().filter((s) => s.state === "warn").length;
  const tone = (): StatusTone | undefined =>
    props.state === "error"
      ? "error"
      : props.state === "done"
        ? warns()
          ? "warn"
          : "ok"
        : props.state === "cancelled"
          ? "info"
          : undefined;
  const elapsed = (): number | null => {
    tick();
    return props.startedAt ? (Date.now() - new Date(props.startedAt).getTime()) / 1000 : null;
  };
  const line = (): string => {
    const all = steps();
    if (props.state === "cancelling") return "Cancelling — finishing the current step…";
    if (props.state === "cancelled") {
      const completed = all.filter((s) => s.state === "done" || s.state === "warn").length;
      return `Cancelled${all.length ? ` after ${completed} of ${all.length} steps` : ""}`;
    }
    if (props.state === "error") {
      const failed = all.find((s) => s.state === "error");
      return failed ? `Failed at ${failed.label}` : "Failed";
    }
    if (props.state === "done")
      return props.summary || `Finished${warns() ? ` with ${warns()}${warns() === 1 ? " warning" : " warnings"}` : ""}`;
    const c = cur();
    const n = near();
    return props.status || (c ? c.label + (c.total ? ` · ${num(c.count)} / ${num(c.total)}` : "") : n ? n.label : "Working…");
  };
  // "bars": overall bar labelled Step i / n, then the current step's own bar. No list; only warn/error details.
  const bars = () => props.layout === "bars" && steps().length > 0;
  const stepNo = () => {
    const n = near();
    return n ? steps().indexOf(n) + 1 : steps().length;
  };
  const stepFrac = (): number | null => {
    const c = cur();
    return c?.total ? (c.count || 0) / c.total : null;
  };
  const listed = () =>
    bars() ? steps().filter((x) => x.detail && (x.state === "error" || x.state === "warn")) : steps();
  const mono: SxStyle = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
  const ellipsis: SxStyle = { whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" };
  const retrying = () => !!props.onRetry && props.state !== "done";
  // Hoisted, not written inline as `onClose={live() ? … : …}`: Solid compiles an inline ternary
  // with dynamic branches into a getter that builds a memo on every read, and Modal reads onClose
  // from its Esc handler, outside any root — each press leaked a memo subscribed to the state.
  const dismiss = () =>
    live() ? props.onBackground && (() => props.onBackground?.()) : props.onClose && (() => props.onClose?.());

  const actions = (
    <Show
      when={live()}
      fallback={
        <>
          <Show when={props.onShowLog}>
            <span style={{ "margin-right": "auto" }}>
              <Button variant="ghost" onClick={() => props.onShowLog?.()}>
                Open Log
              </Button>
            </span>
          </Show>
          <Show when={retrying()}>
            <Button onClick={props.onClose && (() => props.onClose?.())}>{props.closeLabel}</Button>
          </Show>
          <span data-autofocus="">
            <Button
              variant="primary"
              onClick={() => (retrying() ? props.onRetry?.() : props.onClose?.())}
            >
              {retrying() ? "Retry" : props.closeLabel}
            </Button>
          </span>
        </>
      }
    >
      <Show when={props.onBackground}>
        <span data-autofocus="" style={{ "margin-right": "auto" }}>
          <Button variant="ghost" onClick={() => props.onBackground?.()}>
            Run in Background
          </Button>
        </span>
      </Show>
      <Button
        disabled={props.state === "cancelling" || !props.onCancel}
        onClick={() => props.onCancel?.()}
      >
        {props.state === "cancelling" ? "Cancelling…" : "Cancel"}
      </Button>
    </Show>
  );

  return (
    <Show when={props.open}>
      <Modal
        title={props.title}
        tone={tone()}
        icon={tone() ? undefined : <Spinner size={18} />}
        role={props.state === "error" ? "alertdialog" : "dialog"}
        width={props.width}
        inline={props.inline}
        autoFocus={props.autoFocus}
        onClose={dismiss()}
        actions={actions}
      >
        <div style={sx({ display: "flex", flexDirection: "column", gap: "10px" })}>
          <Show
            when={bars() && live()}
            fallback={
              <div style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>
                <span
                  aria-live="polite"
                  style={sx({
                    fontSize: "var(--text-row)",
                    color: props.state === "error" ? "var(--danger-text)" : "var(--ink-body-2)",
                    ...ellipsis,
                  })}
                >
                  {line()}
                </span>
                <div style={sx({ opacity: !live() && props.state !== "done" ? 0.55 : 1 })}>
                  <ProgressBar
                    value={!live() && props.state === "done" ? 1 : frac() || 0}
                    indeterminate={live() && frac() == null}
                  />
                </div>
                <Show when={elapsed() != null || (live() && frac() != null)}>
                  <div style={sx({ display: "flex", alignItems: "baseline", gap: "10px", ...mono, color: "var(--ink-dim)" })}>
                    <span style={sx({ flex: 1, minWidth: 0, ...ellipsis })}>
                      {elapsed() != null
                        ? clock(elapsed() as number) +
                          (live() ? " elapsed" : "") +
                          (live() && props.eta != null ? ` · ~${clock(props.eta)} left` : "")
                        : ""}
                    </span>
                    <Show when={live() && frac() != null}>
                      <span style={sx({ flex: "none", color: "var(--ink-caption)" })}>
                        {Math.round((frac() as number) * 100)}%
                      </span>
                    </Show>
                  </div>
                </Show>
              </div>
            }
          >
            <div aria-live="polite" style={sx({ display: "flex", flexDirection: "column", gap: "5px" })}>
              <div style={sx({ display: "flex", alignItems: "baseline", gap: "10px" })}>
                <span
                  style={sx({ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: "var(--ink-body-2)", ...ellipsis })}
                >
                  {props.state === "cancelling" ? line() : `Step ${stepNo()} / ${steps().length}`}
                </span>
                <Show when={frac() != null}>
                  <span style={sx({ flex: "none", ...mono, color: "var(--ink-caption)" })}>
                    {Math.round((frac() as number) * 100)}%
                  </span>
                </Show>
              </div>
              <ProgressBar value={frac() || 0} />
              <div style={sx({ display: "flex", alignItems: "baseline", gap: "10px", marginTop: "5px" })}>
                <span
                  style={sx({ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: "var(--ink-emph)", ...ellipsis })}
                >
                  {props.status || near()?.label || ""}
                </span>
                <Show when={cur()?.total}>
                  <span style={sx({ flex: "none", ...mono, color: "var(--ink-caption)" })}>
                    {num(cur()?.count)} / {num(cur()?.total)}
                  </span>
                </Show>
              </div>
              <ProgressBar value={stepFrac() || 0} indeterminate={!!cur() && stepFrac() == null} />
              <Show when={elapsed() != null}>
                <span style={sx({ ...mono, color: "var(--ink-dim)", ...ellipsis })}>
                  {`${clock(elapsed() as number)} elapsed${props.eta != null ? ` · ~${clock(props.eta)} left` : ""}`}
                </span>
              </Show>
            </div>
          </Show>
          <div
            style={sx({
              display: "flex",
              flexDirection: "column",
              gap: "10px",
              maxHeight: `${props.maxBody}px`,
              overflowY: "auto",
              scrollbarWidth: "thin",
              margin: "0 -4px",
              padding: "0 4px",
            })}
          >
            <Show when={listed().length}>
              <div
                role="list"
                style={sx({
                  display: "flex",
                  flexDirection: "column",
                  borderRadius: "var(--radius)",
                  background: "var(--well-deep)",
                  border: "1px solid var(--edge-hard)",
                  boxShadow: "var(--well-inset-tall)",
                  padding: "3px 0",
                })}
              >
                <For each={listed()}>
                  {(s) => {
                    const on = () => s.state === "running";
                    const pend = () => s.state === "pending" || s.state === "skipped";
                    return (
                      <div role="listitem">
                        <div
                          style={sx({
                            display: "flex",
                            alignItems: "center",
                            gap: "7px",
                            height: "20px",
                            padding: "0 8px",
                            background: on() ? "rgba(255,255,255,0.04)" : "transparent",
                          })}
                        >
                          <Mark state={s.state} />
                          <span
                            style={sx({
                              flex: 1,
                              minWidth: 0,
                              fontSize: "var(--text-row)",
                              color: pend()
                                ? "var(--ink-disabled)"
                                : on()
                                  ? "var(--ink-emph)"
                                  : s.state === "error"
                                    ? "var(--danger-soft-ink)"
                                    : "var(--ink-cell)",
                              ...ellipsis,
                              textDecoration: s.state === "skipped" ? "line-through" : "none",
                            })}
                          >
                            {s.label}
                          </span>
                          <span style={sx({ flex: "none", ...mono, color: on() ? "var(--ink-caption)" : "var(--ink-dim)" })}>
                            {on() && s.total
                              ? `${num(s.count)} / ${num(s.total)}`
                              : s.state === "skipped"
                                ? "skipped"
                                : dur(s.ms)}
                          </span>
                        </div>
                        <Show when={s.detail && (s.state === "error" || s.state === "warn")}>
                          <div
                            style={sx({
                              margin: "0 8px 3px 29px",
                              ...mono,
                              fontSize: "10px",
                              lineHeight: 1.45,
                              color: s.state === "error" ? "var(--danger-hint)" : "var(--warn-meta)",
                              whiteSpace: "pre-wrap",
                              wordBreak: "break-word",
                              userSelect: "text",
                            })}
                          >
                            {s.detail}
                          </div>
                        </Show>
                      </div>
                    );
                  }}
                </For>
              </div>
            </Show>
            <Show when={log().length}>
              <div style={sx({ display: "flex", flexDirection: "column", gap: "4px" })}>
                <span
                  role="button"
                  tabIndex={0}
                  onClick={() => setLogOpen(!logOpen())}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setLogOpen(!logOpen());
                    }
                  }}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "6px",
                    width: "max-content",
                    cursor: "pointer",
                    ...mono,
                    color: "var(--ink-muted)",
                    outline: "none",
                  })}
                >
                  <span
                    style={sx({ fontSize: "7px", display: "inline-block", transform: logOpen() ? "none" : "rotate(-90deg)" })}
                  >
                    ▾
                  </span>
                  Log
                  <span style={{ color: "var(--ink-dim)" }}>{log().length} lines</span>
                </span>
                <Show when={logOpen()}>
                  <LogText lines={log()} />
                </Show>
              </div>
            </Show>
          </div>
        </div>
      </Modal>
    </Show>
  );
}
