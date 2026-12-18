Forge cursors — 35 pointers in one carved style (light body, hard dark edge, soft drop shadow), 32px with hotspots.

- Real pointer: `cursor: var(--cursor-pointer)` etc. (tokens/cursors.css, opt-in). Each falls back to the native keyword.
- Tinted (a remote player's colour): `style={{ cursor: ForgeCursors.css("default", colour) }}`.
- Drawn in the scene: `<Cursor name x y colour label />` — multiplayer cursors, tutorials, or a chip that follows the pointer ("−40 wood", "Blocked by road").
- Game tools share one pose: handle bottom-right, head top-left, working face down-left, hotspot on the head at (9, 10). New tools: draw upright, face toward −x, `rot(-45, …)`.
- Game tools (what the click does to the world): `place` valid placement · `build` hammer · `repair` wrench · `demolish` · `harvest` sickle (crops) · `chop` axe (trees) · `mine` pickaxe (rock/ore) · `zone` brush (paint zones / stockpiles / farm plots — drag to paint). Swap in when hovering a target the selected unit can act on — the cursor is the verb.
- Game orders (RTS/colony): `move-to` ground marker · `rally` flag · `attack` sword (hover an enemy) · `target` reticle (ranged / ability aim) · `guard` shield · `assign` worker to a building · `pickup` haul an item · `talk` NPC.
- Accent = order/placement, danger = hostile, wood = tool handle. Invalid action = `not-allowed`, never a red-tinted tool.
- Source of truth is `cursors.js`; tokens and `assets/cursors/*.svg` (for engine import) are generated from it.
- Static only — the OS won't animate a CSS cursor; `busy` is a frozen spinner.
