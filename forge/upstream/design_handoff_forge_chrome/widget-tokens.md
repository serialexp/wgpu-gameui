# Widget tokens — Forge dark, full set

## Scope
`tokens.md` and `opaque-colors.md` cover the **application chrome** only — menu bar, sheets,
toolbar, dock panel, context menu, status bar. This file covers the **33 widgets** in the
widget gallery: everything an editor screen is assembled from. Between the two files there are
no remaining undocumented values.

| File | Covers |
|---|---|
| `tokens.md` | Chrome, as authored (with alpha) |
| `opaque-colors.md` | Chrome, resolved to flat sRGB — 75 values against their real parents |
| **this file** | Every widget: controls, fields, containers, data, feedback |

The gallery's own **Foundations** section is the live counterpart to this file: every swatch
there is painted with the literal value the widgets use and labelled with that same literal,
so the palette cannot drift from the code without the drift being visible on screen. Read this
file for the reasoning and the resolution recipe; read Foundations to check a value.

---

## Read this before you implement a single colour

The chrome could be pre-resolved to flat sRGB because every chrome surface has exactly one
parent: a dock tab is always on a dock header, a menu row is always on a sheet. **Widgets do
not work that way.** The same button sits on a toolbar, a panel, a sheet, or a dialog, and its
`rgba(255,255,255,0.16)` face resolves to a different colour on each. There is no single
correct opaque value to hand you.

So this file gives widget colours **as authored, with alpha**, plus the resolution recipe. You
resolve once per host surface at build time and cache the result — you do **not** blend at
paint time.

```
out = dst × (1 − a) + src × a        // straight sRGB, not linear
```

### The host surfaces
Every widget lands on one of these. Both endpoints are already opaque; resolve against the one
at the widget's vertical position, or against the midpoint for a widget shorter than ~24px.

| Host surface | Top | Bottom | Midpoint |
|---|---|---|---|
| App background | `#0a0d0f` | — | `#0a0d0f` |
| Toolbar | `#23282e` | `#161a1e` | `#1d2126` |
| Dock panel body | `#15191d` | `#0f1215` | `#121619` |
| Dock header | `#23272b` | `#181c20` | `#1e2226` |
| Sheet / menu / popover | `#1d2227` | `#14181c` | `#191d22` |
| Menu bar | `#252b31` | `#171b1f` | `#1e2328` |
| Status bar | `#1e2328` | `#13171b` | `#191d22` |
| Dialog / modal | `#1a1e23` | `#101316` | `#15191d` |

The first seven rows are the chrome surfaces from `opaque-colors.md`; the dialog row is
derived from the gallery's own modal, `linear-gradient(180deg, rgba(27,31,36,0.93),
rgba(16,19,22,0.95))` over `#0a0d0f`. Midpoints are the mean of the two endpoints.

Worked example — an idle key face (`0.16` white over `0.06` white) on the toolbar midpoint
`#1d2126`, which is how `#414448` / `#2a2e33` in `opaque-colors.md` were derived. The same
face on a sheet midpoint `#191d22` resolves to `#3d4145` / `#262a2e` instead. One recipe, two
results — that is why this file stays authored.

### The wash vocabulary
Only these values appear. If you are about to implement a wash that is not on this list, it is
a typo.

| White washes | Used for |
|---|---|
| `0.012` – `0.018` | zebra striping, faintest panel tint |
| `0.05` / `0.055` | panel top highlight, splitter inner edge |
| `0.06` / `0.07` | key face bottom, separator highlight, sunken-well bottom line |
| `0.09` – `0.12` | header highlight, hover wash, sheet top highlight |
| `0.15` – `0.19` | key face top (idle), tab active top |
| `0.22` – `0.28` | pressed-key highlight, grip, hover key top |
| `0.3` – `0.5` | ink-on-accent highlight, thumb face |
| `0.7` – `0.9` | curve handle, brightest grip |

| Black washes | Used for |
|---|---|
| `0.2` – `0.25` | soft inner shade |
| `0.3` – `0.36` | well fill (light), pressed inner shadow |
| `0.4` – `0.46` | well fill (standard), key border on light ground |
| `0.5` – `0.55` | key border, panel border, drop line |
| `0.6` – `0.65` | hard edge between regions, separator rule, sunken track |
| `0.7` – `0.75` | sheet border, deepest well |
| `0.8` – `0.9` | curve-editor grid, max contrast edge |

---

## Ink ladder
Text and glyph colours are opaque already and need no resolution. This is the whole ladder —
24 values, each with one job. Two neighbours that look interchangeable are not: the tooltip
hint sits on a darker surface than a menu row, so it is one step brighter.

| sRGB | L | Role |
|---|---|---|
| `#ffffff` | 255 | curve-handle face (selected), gradient endpoint only |
| `#f1f5f9` | 244 | brightest ink — active tab, pressed-key label |
| `#eef2f6` | 241 | key-face icon, hover |
| `#e2e8ee` | 231 | row ink, emphasis |
| `#dbe1e7` | 224 | menu / sheet item |
| `#d5dce2` | 219 | menu title, table cell emphasis |
| `#cfd6dd` | 213 | panel row label, status echo value |
| `#c6ced5` | 205 | table cell, curve handle (idle) |
| `#bdc5cc` | 196 | secondary value text |
| `#b6bec5` | 189 | key-face icon, idle |
| `#aeb6be` | 181 | badge ink (neutral chip) |
| `#9aa2aa` | 161 | input value, panel glyph |
| `#98a0a8` | 159 | tab idle |
| `#8d959d` | 148 | **tooltip** key hint — one step over the menu value, by design |
| `#8b939b` | 146 | body secondary, header key idle |
| `#7d858e` | 132 | status bar, muted body, panel description |
| `#78818a` | 128 | **menu** shortcut / secondary |
| `#737c85` | 123 | field label (mono caps) |
| `#6a737b` | 114 | panel caption, meta |
| `#626b73` | 106 | dim meta |
| `#5d656c` | 100 | disabled label |
| `#4f575e` | 86 | disabled glyph |
| `#464e55` | 77 | disabled shortcut |
| `#3f474e` | 70 | empty-state glyph |

Ink on accent: `#041418` (primary), `#04171d` (latched key label), `#294d55` (secondary text
on an accent row — the 0.68 dimmed form).

Dark widget surfaces that are opaque rather than washes: `#2a3138`, `#171b20`.

---

## Semantic hues
All accents are oklch with a fixed hue per meaning. Chroma and lightness move; hue never does.

| Hue | Meaning | Ladder (L / C) |
|---|---|---|
| **200** | accent, selection, focus, "live" | **27 pairs in use** — 22 called by gallery widgets, 5 more in chrome only. Widest drift in the system; see below. |
| **25** | danger, error, destructive | `0.36/0.13` `0.44/0.14` `0.45/0.15` `0.48/0.17` `0.5/0.14` `0.52/0.18` `0.54/0.18` `0.57/0.17` `0.6/0.18` `0.62/0.13` `0.62/0.18` `0.7/0.15` `0.7/0.19` `0.72/0.16` `0.78/0.14` `0.9/0.11` |
| **75** | warning, stale | `0.44/0.09` `0.53/0.11` `0.78/0.14` `0.82/0.13` `0.85/0.12` |
| **85** | warning ink (on hue-75 ground) | `0.93/0.11` |
| **145** | success, baked, ok | `0.42/0.1` `0.5/0.12` `0.64/0.11` `0.7/0.14` `0.92/0.11` |
| **255** | Z axis only | `0.62/0.11` |

Resolved sRGB for the hue-200 ladder is in `opaque-colors.md` under "Accent, resolved". The
other hues are opaque as authored — convert once and cache.

### Where the system has drifted
Two hues carry more steps than they have meanings, because each surface was tuned in
isolation rather than against a named ladder.

**Hue 200 — 27 pairs.** Taken from the gallery's own call sites: 22 distinct `accent(l, c)` /
`oklch(… 200)` values in widgets, plus 5 that only chrome uses. Accent has one job — marking
state — so this is the worst of it. The clearest single symptom: `0.86/0.09` and `0.86/0.1`
are the same visual role (accent key, hover, gradient top) in `key()` and `keyB()`. Two forks,
two values, one role.

When censusing these yourself, expand ternary arguments: `accent(hover ? 0.86 : 0.82, 0.1)` is
one call site contributing two pairs, and four of the 22 reach the page only that way. A regex
over literal arguments will under-report.

**Hue 25 — 16 pairs.** Danger appears on badges, banners, toasts, buttons and the invalid
ring. Note that a straight collapse to four steps is wrong here: the badge pair
(`0.36/0.13 → 0.45/0.15`) is deliberately darker than the button pair
(`0.57/0.17 → 0.48/0.17`) because a badge is sunken and a button is raised. Merging them
breaks the press physics the whole system rests on. An honest collapse is ~10.

Treat both ladders above as an inventory, not an endorsement. The fix is **naming, not
cutting**: ten named roles cannot drift, sixteen anonymous pairs already have. Add a palette
accessor beside `accent(l, c)` so call sites ask for a role (`danger("ground")`) rather than
restating coordinates, and the count settles itself.

The gallery's Foundations panel renders both censuses, derived from the call sites rather than
copied from this file, so a step added in code and not named here is visible on screen.

### Axis tints (vector fields only)
X `oklch(0.62 0.13 25)` · Y `oklch(0.64 0.11 145)` · Z `oklch(0.62 0.11 255)`. The tag face is
`linear-gradient(180deg, tint, color-mix(in oklch, tint 72%, black))`. A two-axis field reuses
the X and Y tints even when labelled U/V — the tint encodes direction, not letter.

---

## The four shared recipes
Ninety per cent of the gallery is these four things restyled. Build them once.

### 1. The key — everything you press
A **plinth** (the dark socket) wrapping a **face** (the lit plate). Pressing moves the face
down by `travel` and shortens the plinth's bottom padding by the same amount, so the key
displaces rather than shifting. Nothing else in the system animates position.

```
plinth   background rgba(0,0,0,0.6)   (transparent when hollow)
         radius {radius}px · box-sizing border-box
         idle:    padding-top 0            padding-bottom {travel}px
         pressed: padding-top {travel}px   padding-bottom 0
         disabled: opacity 0.45, cursor default, no travel
face     display flex, centred · radius {radius}px · box-sizing border-box
         padding 6px 10px · font-size 11px · weight 500 · line-height 1.2
```

`held` renders the pressed state permanently (that is how a latch is built — there is no
separate latched tone). `disabled` suppresses both press and hover. Five tones:

| Tone | Face (idle / hover / pressed) | Border | Inset | Ink |
|---|---|---|---|---|
| default | white `0.16/0.06` · `0.22/0.1` · `0.09/0.035` | `rgba(0,0,0,0.5)`, pressed `0.55` | `inset 0 1px 0 white 0.18`, hover `0.26`; pressed `inset 0 1px 0 white 0.07, inset 0 2px 3px rgba(0,0,0,0.4)` | `#e2e8ee` / `#f1f5f9` / `#bdc5cc` |
| accent | `0.82/0.68` · `0.86/0.72` · `0.7/0.6` (oklch C≈0.1 h200) | `rgba(0,0,0,0.5)` | `inset 0 1px 0 white 0.5`; pressed `white 0.18 + inset 0 2px 3px rgba(0,0,0,0.3)` | `#04171d`, weight 600, text-shadow `0 1px 0 white 0.25` |
| danger | `oklch(0.57 0.17 25)→(0.48 0.17 25)` · `0.62/0.52` · `0.5/0.44` | `rgba(0,0,0,0.55)` | `inset 0 1px 0 white 0.3`; pressed `white 0.12 + inset 0 2px 3px rgba(0,0,0,0.35)` | `#fdeaea` |
| ghost | `transparent` · `white 0.08` · `white 0.04` | `rgba(0,0,0,0.25)`, hover/pressed `0.4` | none; hover `inset 0 1px 0 white 0.1`; pressed `inset 0 1px 2px rgba(0,0,0,0.3)` | `#c6ced5`, pressed `#9aa2aa` |
| sunken | `rgba(0,0,0,0.45)` flat | `rgba(0,0,0,0.6)` | `inset 0 1px 3px rgba(0,0,0,0.7)` | `#7d858e` |

Default text-shadow is `0 -1px 0 rgba(0,0,0,0.5)` on every tone except accent, which inverts
to `0 1px 0 rgba(255,255,255,0.25)` because its ground is light.

`travel` is 2px default, tokenised (0–4). `radius` is 1px default (0–4). Both are props on the
gallery so you can see the system at other settings.

Sizes: 24×24 toolbar key · 17×17 header key · 18×18 status toggle · 18px-tall chip/cap ·
22px menu row · button is content-width at the default `6px 10px` face padding.

### 2. The well — everything you type or drag into
```
background    rgba(0,0,0,0.42)   ·   focused rgba(0,0,0,0.5)
border        1px solid rgba(0,0,0,0.6)
box-shadow    inset 0 2px 4px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.07)
padding       5px 7px · radius {radius}px · width 100% · box-sizing border-box
font-size     12px · ink #eef2f6 · outline none
focus         border → oklch(0.74 0.11 200)
              box-shadow inset 0 2px 4px rgba(0,0,0,0.6), 0 0 0 2px oklch(0.74 0.11 200 / 0.16)
invalid       border → oklch(0.6 0.18 25)
              box-shadow inset 0 2px 4px rgba(0,0,0,0.6), 0 0 0 2px oklch(0.6 0.18 25 / 0.18)
```
Note the focus ring **replaces** the `0 1px 0` bottom highlight rather than adding to it — the
well loses its lit lower edge while focused, which is what makes the ring read as inset.

Field labels sit outside the well: 9px mono, `0.14em`, uppercase, `#737c85`.

The sunken depth varies by size for containers built on the same idea: `inset 0 1px 2px` for a
chip-height well, `inset 0 1px 3px` for a row, `inset 0 2px 4px` standard, `inset 0 2px 5px`
for a tall body (tree, table, list).

### 3. The sheet — everything that floats
```
background    linear-gradient(180deg, rgba(30,35,40,0.96), rgba(20,24,28,0.97))
border        1px solid rgba(0,0,0,0.75)
box-shadow    0 16px 40px rgba(0,0,0,0.7), 0 2px 6px rgba(0,0,0,0.5),
              inset 0 1px 0 rgba(255,255,255,0.12), inset 0 -1px 0 rgba(0,0,0,0.5)
padding       3px · radius 1px
```
Smaller floats use a shallower drop: popover `0 10px 26px rgba(0,0,0,0.55)`, dock popover and
tooltip `0 6px 18px rgba(0,0,0,0.6)`, both with `inset 0 1px 0 rgba(255,255,255,0.11)`.
Skip `backdrop-filter` — see `opaque-colors.md`.

### 4. The chip — everything that names a state
One recipe, five tones. Sunken, not raised: a badge is stamped into the surface, which is how
it reads as a label rather than a control.
```
padding 1px 7px 2px · radius 1px · 9px mono · 0.08em · uppercase
background  linear-gradient(180deg, {darkTop}, {lightBottom})   ← inverted vs a key
border      1px solid rgba(0,0,0,0.6)   (0.65 on the coloured tones)
box-shadow  draft:    inset 0 1px 2px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.06)
            coloured: inset 0 1px 3px rgba(0,0,0,0.5),  0 1px 0 rgba(255,255,255,0.07)
text-shadow 0 -1px 0 rgba(0,0,0,0.7) draft · 0 -1px 0 rgba(0,0,0,0.6) coloured
```
| Tone | Ground | Ink |
|---|---|---|
| draft | `rgba(0,0,0,0.45)` → `rgba(255,255,255,0.05)` | `#aeb6be` |
| baked | `oklch(0.42 0.1 145)` → `oklch(0.5 0.12 145)` | `oklch(0.92 0.11 145)` |
| stale | `oklch(0.44 0.09 75)` → `oklch(0.53 0.11 75)` | `oklch(0.93 0.11 85)` |
| error | `oklch(0.36 0.13 25)` → `oklch(0.45 0.15 25)` | `oklch(0.9 0.11 25)` |
| live | `oklch(0.4 0.07 200)` → `oklch(0.48 0.08 200)` | `oklch(0.92 0.09 200)` |

Filter chips are the exception — they are **keys**, not chips, because they latch.

---

## Geometry

| Token | Value |
|---|---|
| Radius | 1px default; 2px for panels and grouped containers; 9px only for the colour-picker handle |
| Travel | 2px |
| Row height | 21px panel · 22px menu/list · 23px drag row · 27px document tab |
| Bar height | 24px dock header · 26px menu bar, status bar |
| Control height | 24px key · 18px chip, toggle, cap · 17px header key · 13px scrollbar · 12px slider knob · 10px slider track |
| Gap | 1px (bar items) · 2–3px (key clusters) · 5–6px (chips, fields) · 9–12px (panel sections) · 18px (panel grid) |
| Panel padding | 14px |
| Splitter | 6px wide; 2×26px grip |

### Type scale
IBM Plex Sans for UI text, IBM Plex Mono for shortcuts, metadata, numerics, labels, console.
Nothing in the chrome exceeds 11.5px.

| Size | Use |
|---|---|
| 9px mono, 0.12–0.16em, uppercase | field labels, panel captions, badges, axis tags |
| 10px mono | shortcuts, metadata, counts, status bar, readouts |
| 10.5px | dense row text |
| 11px | panel rows, tabs, tooltips, list items, chips |
| 11.5px | menu items, buttons, table cells |
| 12px | panel body copy |

---

## Motion
Three keyframes, all in the gallery's helmet. Everything else is instant — no fades on hover,
no transitions on press.

| Name | Keyframes | Applied as |
|---|---|---|
| `spin4a` | `to { transform: rotate(360deg) }` | `spin4a 0.75s linear infinite` — busy spinner, 16px, `border: 2px solid rgba(255,255,255,0.12)` with one accent edge |
| `shimmer4a` | `0% { background-position: -180px 0 }` `100% { background-position: 180px 0 }` | `shimmer4a 1.1s linear infinite` — skeleton rows |
| `pulse4a` | `0%, 80%, 100% { opacity: 0.25 }` `40% { opacity: 1 }` | `pulse4a 1.1s ease-in-out infinite`, plus `animation-delay: {index × 0.15}s` — progress dots, live indicator |

The `pulse4a` stagger is load-bearing: without the 0.15s per-dot delay the three dots blink in
unison instead of reading as a sequence.

**Indeterminate progress is not a CSS animation.** It is a 34%-wide bar whose `left` is driven
from application state: `left = ((tick × 3) mod 134) − 34` percent, where `tick` advances
every 120ms. So it travels `-34% → 99%` in 3% steps and repeats every ~5.4s. The fill is
`linear-gradient(90deg, transparent, oklch(0.78 0.1 200), transparent)`. Implement it on your
frame clock rather than as a keyframe — the gallery drives it this way so the bar stays in
step with the rest of the app's tick.

---

## Z-order
Contract, unchanged from `tokens.md` and now obeyed by the gallery itself:

| Layer | z-index |
|---|---|
| Panel content, inline overlays | auto / 3 |
| Sticky chrome (bars, gallery nav) | 30–40 |
| Sheets: dropdown, combo, popover, menu | 50 |
| Tooltips | 60 |
| Drag proxy / ghost | 90 |

---

## The inspector — the one named assembly
Every application in this family needs a property panel, so it is specified here rather than
reassembled per app. It introduces **no new colours and no new primitives** — it is the four
recipes above in a fixed arrangement. Implement the arrangement, not a new widget.

```
panel     width 272px · radius 2px · overflow hidden
          background linear-gradient(180deg, #15191d, #0f1215)      ← dock panel body
          border 1px solid rgba(0,0,0,0.6)
          box-shadow 0 10px 26px rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.05)
header    24px dock header (#23272b → #181c20), inset 0 1px 0 white 0.09
          held key = the tab · ghost 17px keys for pin and close (close at margin-left auto)
body      padding 11px · gap 12px · scroller, max-height 452px
footer    8px 10px · status-bar gradient (#1e2328 → #13171b) · border-top rgba(0,0,0,0.6)
```

### Property row
One 21px row, **label left / value right** on a 52px label column (11px for a single axis
letter). Never label-above-field: it doubles panel height and buys nothing at this density.

| Part | Spec |
|---|---|
| Label | 9px mono, `0.1–0.12em`, uppercase, `#737c85`; `cursor: ew-resize` — the label *is* the scrub handle |
| Label, scrubbing | `oklch(0.82 0.1 200)` |
| Well | 21px tall, `inset 0 1px 3px rgba(0,0,0,0.6)` (row depth, not the 2px standard), value right-aligned 10.5px mono `#eef2f6` |
| Stepper | 14px column inside the well's right edge, `border-left 1px solid rgba(0,0,0,0.6)`, two hollow keys at `travel: 1` |
| Unit | 9px mono `#626b73`, inside the well, left of the stepper |
| Group header | 21px row, 7px chevron (`rotate(-90deg)` when collapsed), 9px mono `0.16em` label, right-aligned summary `#5d656c`, `inset 0 -1px 0 rgba(0,0,0,0.45)` rule, hover `rgba(255,255,255,0.05)` |

### File / asset field
A well, not a button — the linked file is a *value*, so it reads on the same row as every other
value. Two 17px ghost keys sit inside the well's right edge: `…` browse (always) and `×` clear
(only when a file is linked), both `stopPropagation` so they don't retrigger the well's own
click-to-browse.

| State | Glyph | Name | Meta line |
|---|---|---|---|
| Linked | `◧` in `oklch(0.72 0.09 200)` | 10.5px mono `#eef2f6`, ellipsised | `#626b73` — dimensions · format · size |
| Empty | `◧` in `#4f575e` | `#6a737b` "No file — click to browse" | `#5d656c` — accepted formats |
| Mixed | `◧` in `#4f575e` | `#5d656c` "Mixed" | count of distinct values |

The meta line is a second row indented to the value column (`padding-left: 59px` = 52px label
+ 7px gap), 9px mono. It carries what the filename cannot: resolution, codec, weight. Clearing
sets the value to null and keeps the row — the row never disappears, or the panel would
reflow under the pointer.

### The three selection states
All three are the same panel; do not build separate views.

| State | Identity | Fields | Footer |
|---|---|---|---|
| Single | `live` chip + name well + path meta | real values | Apply gated on dirty |
| Multiple | `live` chip reads "3 objects", name well disabled at `opacity 0.5` | **em dash `—` in `#5d656c`** — never the first object's value; an edit writes to all | as single |

Mixed applies to **every** control in the panel, not just numeric wells, and to the group
summaries too — a header that reads `100% · normal` over a mixed body is a lie. Non-numeric
forms: slider paints no fill and no knob (bare sunken track) with a `—` readout; checkbox
takes the `default` tone with a `–` glyph, never `accent` + `✓`; dropdown trigger reads
`Mixed`; swatch falls back to `rgba(0,0,0,0.45)`; file field reads `Mixed` with a count in its
meta line. Mixed controls are inert — a mixed slider does not accept a drag, since the first
pixel of movement would silently flatten three different values.
| Nothing | — | empty state: `◫` at 22px `#3f474e`, 11.5px `#6a737b` line, 10.5px `#5d656c` hint | Delete disabled |

### Footer contract
One commit for the whole panel — **no per-group Apply**. Apply is `accent` and `disabled`
(`opacity 0.45`) until a value differs from the applied baseline; the same edit raises a
`stale`-toned **Edited** chip in the identity block. Revert is `ghost`, same gate. Delete is
`danger` and is the only danger-toned key on the surface, pushed right by `margin-left: auto`
so it cannot be hit while reaching for Apply.

Dirty is a comparison against a stored baseline snapshot, not a flag set by each editor — a
value scrubbed away and back is not dirty.

## Not tokens
Values in the gallery that are **sample content**, not part of the system. Do not lift these.

- Gradient-ramp default stops `#0b1b24` `#2f6e7c` `#d9a441` `#f4ece0`
- Asset-thumbnail fills `#0d1e26` `#1d3a44` `#16303a` `#24505c` `#2d5c68`
- Colour-picker hue strip: pure `#ff0000` `#ffff00` `#00ff00` `#00ffff` `#0000ff` `#ff00ff`
  — a real hue ramp, correct as-is
- Banner and toast tinted inks `#fff5f3` `#fdeaea` `#f0d2d2` `#e0d6c4` are derived per tone;
  build them from the hue ladders rather than copying

## Consolidation applied
Before consolidation the gallery carried 97 distinct hex values, of which 29 were drift — the
same ink typed slightly differently in different panels, e.g. `#eef2f6` and `#eef2f5`
(ΔL 0.1), `#7d858e` / `#7b848d` / `#7b838b`, `#9aa2aa` / `#9aa3ac`. Each was merged into its
canonical neighbour above, preferring whichever value `tokens.md` already documented, which
took the file to 68 and the ink ladder to its 24 closed steps. All merges were within 6
luminance and most within 2, so the gallery is unchanged to the eye.

The file now holds 83 distinct hex values. The rise from 68 is not drift returning: the
Foundations panel added the eight host surfaces and the resolved chrome steps as literal
swatch fills, so those values are now painted on the page as well as described here. Of the
83, roughly a third are not tokens at all — see **Not tokens** above, plus the gallery's own
page furniture (nav, section chrome, page background), which no application surface uses.

The ink ladder and the wash vocabulary in this file are therefore closed sets. Hue 25 is not,
and is flagged above.
