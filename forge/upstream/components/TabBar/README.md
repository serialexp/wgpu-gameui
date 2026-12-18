Touch bottom tabs. **Aliases:** bottom navigation, tab bar. Mobile only — desktop uses DocumentTabs / SpanTabs.

```jsx
<TabBar safeBottom={34} value={tab} onChange={setTab} tabs={[
  { id: "sessions", label: "Sessions", glyph: "rows", badge: 2 },
  { id: "approvals", label: "Approvals", glyph: "check-circle" },
  { id: "settings", label: "Settings", glyph: "gear-six" }]} />
```

3–5 top-level destinations, always labelled. The bar is made of the tabs: full-width 52pt keys joined by 1px seams. The home-indicator inset below is dead space — a dark strip under a seam, never tappable. Idle tabs are raised plates; active = pressed flush with the bar floor, accent ink. Never sunk below the bar — it floats over content. Badges are CountBubbles — arriving work, not state.

**Rail:** `orientation="rail"` on tablet landscape (≥ 1000pt wide) — the keys stack down the left edge at 64pt each, and the content gets the full height. Pair it with SplitView: rail · list column · detail. A conversation in a split view keeps the rail; only a stacked push hides the bar.
