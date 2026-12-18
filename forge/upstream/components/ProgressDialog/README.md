Progress dialog — for tasks long enough to watch (build, bake, import) but that block editing. The app runs the task and feeds `state`, `steps` and `log`.

```jsx
<ProgressDialog title="Building Level_01" state={state} steps={steps} startedAt={t0} eta={eta} log={lines}
  onCancel={() => { setState("cancelling"); task.cancel(); }} onBackground={hideToStatusBar} onClose={close} onRetry={rebuild} onShowLog={openConsole} />
```

- Use it when the user should wait. Short or non-blocking work uses ProgressBar in a panel, or a Toast / status bar item. "Run in Background" should hand off to exactly that.
- Title icon: spinner while running; the tone badge when finished (ok, warn if any step warned, error, info for cancelled).
- Three shapes: no `steps` → one bar + status (single job). `layout="bars"` → overall bar "Step 2 / 3", then the current step's label, count (`2,343 / 39,888`) and its own bar; use when step names matter less than item counts or there are many items per step. Default `"list"` → step list; use when users care which stage failed or is slow.
- In `bars` the list is hidden, but warn/error steps with `detail` still appear once finished.
- Layout: status line (the main information — never squeezed) · bar · mono meta row (elapsed · ~ETA left ··· %). Between steps the status names the next step.
- Steps + log scroll inside `maxBody` (220px) so the title, bar and keys are always reachable.
- Overall bar is derived from steps (done + the running step's count/total) unless `progress` is given; `progress={null}` sweeps. Elapsed clock ticks from `startedAt`; ETA only if the app can estimate it.
- Steps: ○ pending · spinner running (with `count / total`) · ok / warn / error badge with duration · struck-through skipped. Warn and error steps show `detail` underneath.
- Keys while running: [Run in Background] ··· [Cancel]. Esc means background, never cancel. Cancel → app sets `cancelling` (key disabled, "Cancelling…") until the task actually stops.
- Finished: [Open Log] ··· [Close]; after error or cancel with `onRetry`: [Close] [Retry]. The bar dims when the task didn't complete.
- Log is collapsed by default, follows the tail while scrolled to the bottom.
