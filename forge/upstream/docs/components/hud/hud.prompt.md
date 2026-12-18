HUD building blocks (StatBar, ItemSlot, WorldMarker, HoverRef) — generic pieces for in-game HUDs. Game-specific panels (build menu, clock, quotas) are compositions; see `ui_kits/city-hud/`.

- StatBar: needs, stats, skills, health. Keep the fill neutral; colour only through `low` / `critical`. Use `tone="good"` sparingly (health-style meters).
- ItemSlot: 40px in panels, 32px in hotbars. Paper-doll layouts are the game's job — arrange slots in a grid.
- WorldMarker: one per world issue ("No crop assigned"). Recompute screen x/y each frame from the camera; pass the viewport `bounds` so off-screen markers clamp to the edge and point at their target. Click = pan camera.
- All three sit on `hudGlass` (viewport/HudBar) surfaces. wgpu-gameui can skin the panel behind them with its nine-slice primitive.
- HoverRef: inline terms in game prose (event log, codex, item descriptions). One colour per kind of thing — keep it consistent across the game. Use `card` for the standard title/stats/meters/body layout; nest HoverRefs in `body` for drill-down. Don't use for UI chrome — that's Tooltip.
