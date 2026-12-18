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
- **Fields with `value` are controlled, as in React.** Solid writes an
  input's `value` only when the prop changes, so an owner that keeps its
  value would leave typed text showing. Text inputs call
  `keepControlled(el, props.value)` after `onChange`, which puts the owner's
  value back; without `value` (or with `defaultValue`, read once) the field
  is uncontrolled. Upstream's `onChange` on a text field is `onInput` here.
- **Stopping a press uses a native listener** (`on:mousedown`). Solid
  delegates `onMouseDown` to the document, where `stopPropagation` comes too
  late for other document-level listeners (see MenuSheet below), so every
  port that stops a press does it on the element, as React effectively does.
  The same goes for a stopped key (`Modal`'s Escape) and for handlers a
  component takes to layer on another (`Sheet`'s `onKeyDown`/`onMouseDown`).
- **What upstream redoes per render is observed instead.** Solid doesn't
  re-run a component, so `ScrollArea` re-measures on a MutationObserver over
  its content and a ResizeObserver on the scroller, where upstream's effect
  re-runs whenever its children change.
- **A token a port publishes inline is a token.** `ScrollArea` sets
  `--scroll-gutter` on its scroller for the rows inside to read;
  `lint:ports` counts such quoted `"--name":` style keys as defined.
- **A component's own keyframes stay with the component.** `StatusDot`
  adds its `forge-dot-breathe` keyframes and reduced-motion rule to the
  document once, on first mount, as upstream does; the token sheets carry
  only the system's shared loops (`--motion-spin`, `-shimmer`, `-pulse`).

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
- `wellStyle`, `FIELD_H` (upstream's `forms/wellStyle.js`, exported for
  composites that draw a well) and `keepControlled` (see above).
- `normOption(option)`: Dropdown's and ComboBox's option normaliser (upstream
  has a copy in each file).
- `pagerCells(page, count)`: the Pager's strip as data (upstream computes it
  inline), so the window is testable on its own.
- `data-scroll-thumb` on ScrollArea's thumb, for tests and tools to find it.
- The `*Props` interfaces, and `KeyTone`, `IconWeight`, `MenuItem`,
  `ToolbarTool`, `RadioOption`, `SearchScope`, `NormalOption`,
  `WellOptions`, `StatusTone`, `PagerCell`, `SegmentedTab`, `SpanTab`,
  `DocumentTab`, `BadgeTone`, `BannerTone`, `StatusDotTone`, `ToastTone`,
  `TooltipSide`: upstream's inline prop types, named.
