Touch composer for a pushed conversation screen. **Aliases:** chat input, prompt bar, message box.

```jsx
<Composer value={draft} onChange={setDraft} onSend={send} onStop={stop} running={busy} offline={!connected}
  context={{ used: 157000, max: 340000 }} onContext={() => openSessionSheet("context")} safeBottom={20} />
```

- Hide the TabBar on a pushed conversation — the composer owns the bottom edge.
- One primary key: Send (accent, ↑). While running, Stop (danger, ■) takes the slot; Send reappears beside it only when there's text.
- Compact and Clear are not keys here. The context meter opens the session sheet (TouchSheet) at its Context section.
- Connection: `offline` only — being connected is the norm and draws nothing (no "Live" label). Repo state (commits ahead ↑1) is project info: it goes in the AppBar subtitle beside the path, not here.
- Session settings (title, Generate title, provider, Compact, Clear) live in a TouchSheet from the AppBar ⋯ cell — never a dropdown over the transcript.
