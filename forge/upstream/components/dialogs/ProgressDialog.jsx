import React from "react";
import { Modal } from "../layout/Modal.jsx";
import { Button } from "../keys/Button.jsx";
import { ProgressBar } from "../forms/ProgressBar.jsx";
import { Spinner } from "../feedback/Spinner.jsx";
import { StatusIcon } from "../feedback/StatusIcon.jsx";

const clock = s => { s = Math.max(0, Math.round(s)); return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0"); };
const num = n => Number(n || 0).toLocaleString("en-US");
const dur = ms => ms == null ? "" : ms < 1000 ? ms + " ms" : (ms / 1000).toFixed(ms < 10000 ? 1 : 0) + " s";

function Mark({ state }) {
  const box = { width: "14px", height: "14px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center" };
  if (state === "running") return <span style={box}><Spinner size={12} /></span>;
  if (state === "done") return <span style={box}><StatusIcon tone="ok" size={14} /></span>;
  if (state === "warn") return <span style={box}><StatusIcon tone="warn" size={14} /></span>;
  if (state === "error") return <span style={box}><StatusIcon tone="error" size={14} /></span>;
  return <span style={{ ...box, fontSize: state === "skipped" ? "10px" : "8px", color: "var(--ink-disabled-glyph)" }}>{state === "skipped" ? "–" : "○"}</span>;
}

// Long task in a modal: overall bar, step list, raw log on demand. The app runs the task and feeds state.
// state: running → (cancelling →) done | error | cancelled. Esc while running = Run in Background (never Cancel).
// steps = [{ id, label, state: "pending"|"running"|"done"|"warn"|"error"|"skipped", count?, total?, ms?, detail? }]
export function ProgressDialog({ open = true, title, state = "running", steps = [], progress, status, startedAt, eta, log = [], defaultLogOpen = false, summary,
  onCancel, onBackground, onClose, onRetry, onShowLog, closeLabel = "Close", width = 400, maxBody = 220, layout = "list", inline, autoFocus }) {
  const [logOpen, setLogOpen] = React.useState(defaultLogOpen);
  const [, tick] = React.useState(0);
  const logBox = React.useRef(null);
  const live = state === "running" || state === "cancelling";
  React.useEffect(() => { if (!live || !startedAt) return; const id = setInterval(() => tick(t => t + 1), 1000); return () => clearInterval(id); }, [live, startedAt]);
  React.useLayoutEffect(() => { const b = logBox.current; if (b && b.scrollHeight - b.scrollTop - b.clientHeight < 40) b.scrollTop = b.scrollHeight; }, [log.length, logOpen]);
  if (!open) return null;

  const cur = steps.find(s => s.state === "running");
  // Between steps nothing is running for a tick — name the step that's about to start, not "Working…".
  const near = cur || steps.find(s => s.state === "pending");
  const done = steps.filter(s => s.state === "done" || s.state === "warn" || s.state === "skipped").length;
  const frac = progress !== undefined ? progress : steps.length ? (done + (cur && cur.total ? (cur.count || 0) / cur.total : 0)) / steps.length : null;
  const warns = steps.filter(s => s.state === "warn").length;
  const completed = steps.filter(s => s.state === "done" || s.state === "warn").length;
  const failed = steps.find(s => s.state === "error");
  const tone = state === "error" ? "error" : state === "done" ? (warns ? "warn" : "ok") : state === "cancelled" ? "info" : undefined;
  const elapsed = startedAt ? (Date.now() - new Date(startedAt)) / 1000 : null;
  const line = state === "cancelling" ? "Cancelling — finishing the current step…"
    : state === "cancelled" ? "Cancelled" + (steps.length ? " after " + completed + " of " + steps.length + " steps" : "")
    : state === "error" ? (failed ? "Failed at " + failed.label : "Failed")
    : state === "done" ? (summary || "Finished" + (warns ? " with " + warns + (warns === 1 ? " warning" : " warnings") : ""))
    : status || (cur ? cur.label + (cur.total ? " · " + num(cur.count) + " / " + num(cur.total) : "") : near ? near.label : "Working…");
  // "bars": overall bar labelled Step i / n, then the current step's own bar. No list; only warn/error details.
  const bars = layout === "bars" && steps.length > 0;
  const stepNo = near ? steps.indexOf(near) + 1 : steps.length;
  const stepFrac = cur && cur.total ? (cur.count || 0) / cur.total : null;
  const listed = bars ? steps.filter(x => x.detail && (x.state === "error" || x.state === "warn")) : steps;
  const mono = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" };
  const finished = !live;

  const actions = live ? <React.Fragment>
    {onBackground ? <span data-autofocus="" style={{ marginRight: "auto" }}><Button variant="ghost" onClick={onBackground}>Run in Background</Button></span> : null}
    <Button disabled={state === "cancelling" || !onCancel} onClick={onCancel}>{state === "cancelling" ? "Cancelling…" : "Cancel"}</Button>
  </React.Fragment> : <React.Fragment>
    {onShowLog ? <span style={{ marginRight: "auto" }}><Button variant="ghost" onClick={onShowLog}>Open Log</Button></span> : null}
    {onRetry && state !== "done" ? <Button onClick={onClose}>{closeLabel}</Button> : null}
    <span data-autofocus=""><Button variant="primary" onClick={onRetry && state !== "done" ? onRetry : onClose}>{onRetry && state !== "done" ? "Retry" : closeLabel}</Button></span>
  </React.Fragment>;

  return (
    <Modal title={title} tone={tone} icon={tone ? undefined : <Spinner size={18} />} role={state === "error" ? "alertdialog" : "dialog"} width={width} inline={inline} autoFocus={autoFocus}
      onClose={live ? onBackground : onClose} actions={actions}>
      <div style={{ display: "flex", flexDirection: "column", gap: "10px" }}>
        {bars && live ? (
          <div aria-live="polite" style={{ display: "flex", flexDirection: "column", gap: "5px" }}>
            <div style={{ display: "flex", alignItems: "baseline", gap: "10px" }}>
              <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: "var(--ink-body-2)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{state === "cancelling" ? line : "Step " + stepNo + " / " + steps.length}</span>
              {frac != null ? <span style={{ flex: "none", ...mono, color: "var(--ink-caption)" }}>{Math.round(frac * 100)}%</span> : null}
            </div>
            <ProgressBar value={frac || 0} />
            <div style={{ display: "flex", alignItems: "baseline", gap: "10px", marginTop: "5px" }}>
              <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: "var(--ink-emph)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{status || (near ? near.label : "")}</span>
              {cur && cur.total ? <span style={{ flex: "none", ...mono, color: "var(--ink-caption)" }}>{num(cur.count)} / {num(cur.total)}</span> : null}
            </div>
            <ProgressBar value={stepFrac || 0} indeterminate={!!cur && stepFrac == null} />
            {elapsed != null ? <span style={{ ...mono, color: "var(--ink-dim)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{clock(elapsed) + " elapsed" + (eta != null ? " · ~" + clock(eta) + " left" : "")}</span> : null}
          </div>
        ) : (
        <div style={{ display: "flex", flexDirection: "column", gap: "5px" }}>
          <span aria-live="polite" style={{ fontSize: "var(--text-row)", color: state === "error" ? "var(--danger-text)" : "var(--ink-body-2)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{line}</span>
          <div style={{ opacity: finished && state !== "done" ? 0.55 : 1 }}>
            <ProgressBar value={finished && state === "done" ? 1 : frac || 0} indeterminate={live && frac == null} />
          </div>
          {elapsed != null || (live && frac != null) ? (
            <div style={{ display: "flex", alignItems: "baseline", gap: "10px", ...mono, color: "var(--ink-dim)" }}>
              <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{elapsed != null ? clock(elapsed) + (live ? " elapsed" : "") + (live && eta != null ? " · ~" + clock(eta) + " left" : "") : ""}</span>
              {live && frac != null ? <span style={{ flex: "none", color: "var(--ink-caption)" }}>{Math.round(frac * 100)}%</span> : null}
            </div>
          ) : null}
        </div>
        )}
        <div style={{ display: "flex", flexDirection: "column", gap: "10px", maxHeight: maxBody + "px", overflowY: "auto", scrollbarWidth: "thin", margin: "0 -4px", padding: "0 4px" }}>
        {listed.length ? (
          <div role="list" style={{ display: "flex", flexDirection: "column", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)", padding: "3px 0" }}>
            {listed.map(s => {
              const on = s.state === "running", pend = s.state === "pending" || s.state === "skipped";
              return (
                <div key={s.id} role="listitem">
                  <div style={{ display: "flex", alignItems: "center", gap: "7px", height: "20px", padding: "0 8px", background: on ? "rgba(255,255,255,0.04)" : "transparent" }}>
                    <Mark state={s.state} />
                    <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", color: pend ? "var(--ink-disabled)" : on ? "var(--ink-emph)" : s.state === "error" ? "var(--danger-soft-ink)" : "var(--ink-cell)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textDecoration: s.state === "skipped" ? "line-through" : "none" }}>{s.label}</span>
                    <span style={{ flex: "none", ...mono, color: on ? "var(--ink-caption)" : "var(--ink-dim)" }}>{on && s.total ? num(s.count) + " / " + num(s.total) : s.state === "skipped" ? "skipped" : dur(s.ms)}</span>
                  </div>
                  {s.detail && (s.state === "error" || s.state === "warn") ? (
                    <div style={{ margin: "0 8px 3px 29px", ...mono, fontSize: "10px", lineHeight: 1.45, color: s.state === "error" ? "var(--danger-hint)" : "var(--warn-meta)", whiteSpace: "pre-wrap", wordBreak: "break-word", userSelect: "text" }}>{s.detail}</div>
                  ) : null}
                </div>
              );
            })}
          </div>
        ) : null}
        {log.length ? (
          <div style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
            <span role="button" tabIndex={0} onClick={() => setLogOpen(!logOpen)} onKeyDown={e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); setLogOpen(!logOpen); } }}
              style={{ display: "flex", alignItems: "center", gap: "6px", width: "max-content", cursor: "pointer", ...mono, color: "var(--ink-muted)", outline: "none" }}>
              <span style={{ fontSize: "7px", display: "inline-block", transform: logOpen ? "none" : "rotate(-90deg)" }}>▾</span>Log<span style={{ color: "var(--ink-dim)" }}>{log.length} lines</span>
            </span>
            {logOpen ? (
              <pre ref={logBox} style={{ margin: 0, padding: "6px 8px", height: "96px", overflow: "auto", scrollbarWidth: "thin", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)",
                fontFamily: "var(--font-mono)", fontSize: "10px", lineHeight: 1.5, color: "var(--ink-muted)", whiteSpace: "pre-wrap", wordBreak: "break-word", userSelect: "text" }}>{log.join("\n")}</pre>
            ) : null}
          </div>
        ) : null}
        </div>
      </div>
    </Modal>
  );
}
