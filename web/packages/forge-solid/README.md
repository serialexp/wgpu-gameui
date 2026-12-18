# @aeolun/forge-solid

Forge, the wgpu-gameui design system, as SolidJS components: a port of the
Forge DS JSX (`forge/upstream/`, snapshot 1797569150-6948), one `.tsx` per
upstream `.jsx` at the same relative path. The package ships source; consumers
compile it with their Solid transform. The design, the themes and how to
consume it are in `docs/design/forge-web.md`.

## Conventions every port shares

- **Props follow the upstream `.d.ts`.** React types become Solid ones
  (`JSX.Element` for `ReactNode`), and `ref` props are ref callbacks
  (`MenuSheet`'s `sheetRef`).
- **`style` props take React-form objects** (camelCase or kebab-case, bare
  numbers given `px` as React does), merged last through `sx()`, so upstream's
  style objects and a consumer's `style` read the same.
- **Event handlers read their props when they run.** Solid binds a handler
  once, so where upstream swaps handlers per render (`onClick={disabled ?
  undefined : onClick}`), the port checks the prop inside one handler.

## Deviations

Where a port behaves differently from upstream, a `// Deviation:` comment in
the source says why. The list:

- **`chrome/MenuSheet`: the sheet stops mousedown with a native listener.**
  Solid delegates `onMouseDown` to the document, where stopping propagation
  comes too late to keep the press from other document-level outside-press
  listeners; React's root listener stops it before they run.

## Additions

Exports upstream doesn't have, each small and used by the ports:

- `isIconName(glyph)`: whether `renderGlyph` would draw `glyph` as a
  Phosphor icon.
- `toneStyle(tone, pressed, hovered)`: `Key`'s face colours, for composites
  that draw a key face themselves.
- The `*Props` interfaces, and `KeyTone`, `IconWeight`, `MenuItem`,
  `ToolbarTool`: upstream's inline prop types, named.
