# Settings window

**Status:** In progress
**Last updated:** 2026-12-11 (Forge refresh: OS window title bar)

## Implementation status

Tracking the gap between this design and what's on the main branch.

### Done

- [x] Tab-switch intents: `NavInput::tab_next` / `tab_prev`, filled by L1/R1 and Ctrl+Tab / Ctrl+Shift+Tab; shoulders stop cycling focus (72c05f2)
- [x] Settings schema types: tabs → pages → sections → settings, with keys, defaults, descriptions, keywords (`widgets/settings/schema.rs`, c1e308b)
- [x] Sparse value store (`SettingsValues`): only non-default values kept; changed counts per page and tab (`widgets/settings/values.rs`, c1e308b)
- [x] Setting kinds: text, toggle, number, slider, choice (segmented), dropdown (static and caller-supplied options), key binding, action button (c1e308b)
- [x] The widget: tab strip along the top with changed dots, page nav column, scrolling page, footer (`SettingsView`), and the window around it (`SettingsWindow`) (c1e308b)
- [x] Per-setting changed dot, reset button, unavailable state; per-page Restore Defaults (c1e308b)
- [x] Search across every tab, with results replacing the nav list (c1e308b)
- [x] Custom pages: caller hooks that plan and draw a page's rows in the page area, searchable and restorable (c1e308b)
- [x] Gamepad walk-through: L1/R1 tabs, d-pad between pages, rows and reset keys, B steps back then closes (c1e308b)
- [x] Single-tab schema hides the tab strip; a one-page schema hides the nav column (c1e308b; see the 2026-11-30 note under Goals)
- [x] Fold `SettingsForm` into the new widget: `SettingsForm` / `SettingsSpec` / `SettingField` removed, `tests/menu_gallery.rs` moved over (c1e308b)
- [x] Gallery entries and screenshot tests in Forge and Overlay: `widget_gallery` sections `settings/SettingsView` and `settings/SettingsWindow`, plus the one-tab case in `menu_gallery` (c1e308b)
- [x] Forge refresh, section headers: 28 px strip with the two-line edge, 0.16 em tracking, and an optional count, action key and description; public `SettingSection` for custom pages (replaces `settings_section`); gallery section `settings/SettingSection` (fc18986). The description wraps greedily, not with Forge's `textWrap: pretty` (in TODO.md)
- [x] Forge refresh, page list: badges a page reports itself, in a tone (`SettingsHooks::page_badge`, `PageBadge`, `PageBadgeTone`); changed counts in the dirty accent; search counts in the match accent; the open row's raised face; Phosphor glyphs by name; the column's outer light line; `nav_width` (baf5519). Two small differences from Forge: the focus ring follows the focused row rather than only the open one, and a glyph's `:weight` suffix isn't read, since only the regular Phosphor weight is bundled
- [x] Forge refresh, rows: the changed dot in the dirty accent with its glow, the carved label 3 px down, the 17 px reset key, the search's match lit in a label, an unavailable row at 0.45 in its own inks and deaf to input (`UiContext::inert_scope`), and `SettingsHooks::hidden`, which also drops a hidden setting from the counts and from Restore Defaults (edb4101). Two differences from Forge: the reason an unavailable row gives shows as a line under its description (Forge puts it in a tooltip, which a gamepad can't reach), and Forge's `restart` tag isn't ported (nothing uses it yet)
- [x] Forge refresh, mixed pages: `SettingsPage::custom_rows(tag)` follows a page's sections with the app's rows; the page's changed count and search count add up both, and Restore Defaults works while either part has something to restore, calling `restore_custom` only when the rows do; gallery Saves page (8406dee)
- [x] Forge refresh, `SettingKind::Path`: `Setting::file` / `Setting::folder` (with `.placeholder` and `.accept`) draw a mono field and a "…" key 4 px after it; the key reports `SettingsOutput::browse` and the app opens its own picker; a gamepad steps field → browse key → reset key; gallery Saves page "Files" section (6278847). The key's tooltip on hover and focus, `SettingsHooks::can_browse` for the off "No file system connected" state, and `SettingsState::draw_tooltip_layer`; gallery hovered cases (b5f1f2f)
- [x] Forge refresh, `SettingStatus` / `SettingStatusTone`: the 6 px dot in Forge's `StatusDot` tones (glow, dark ring, light top edge; idle unlit grey; off an empty socket) on the middle of the word's x-height, the mono 10 px word in the tone's ink, the muted 10.5 px detail on 14 px lines wrapping under itself; `height` / `draw` for custom pages; gallery section `settings/SettingStatus` (e8ce08e). The detail wraps greedily, not with Forge's `textWrap: pretty`, as the section description does

- [x] Custom rows with several keys: `CustomRow::stops` (`CustomStop`, `StopArrows`) replaces the single focus id; setting rows use the same line (field → browse → reset), so a gamepad walks any row's keys left to right and lands on a row's first key going up or down. `CustomFrame::tooltip` gives custom rows hover and focus tooltips through `draw_tooltip_layer` (e0eb7f8). Groundwork for `SettingList`, whose rows hold a switch and an edit key, and whose editor has up/down keys and a Remove / Done footer
- [x] Forge refresh, `SettingField`: an editor's field, the carved 11 px label 4 px down in a 92 px column, the app's control 10 px after it, and under the control, 4 px apart, the 10.5 px errors in the danger ink or, while there are none, the muted hint on 1.4 lines; `height` / `draw` (which gives back the control's rect) and `invalid` for the control's error ring; gallery section `settings/SettingField` (199b544). Lines wrap greedily, not with `textWrap: pretty`
- [x] Forge refresh, `SettingList`: collapsed rows (12 px grip, 16 px number, the app's summary at 0.45 while off, switch, 17 px edit key, 7 px padding, the row rule) and the editor well 6 px in from its neighbours (24 px head with number, caps title and the up / down keys, the end one off; the app's `SettingField` rows 10 px apart; the footer band with Remove, the mono note and Done). Drag to reorder past a 3 px threshold, with the dragged item at 0.35 and Forge's 2 px accent slot line; a double click on a summary opens it; opening, closing and removing from the keyboard hand the focus on (first field or Done, the edit key, the item that took the removed one's place). `UiContext::drag_capture`; gallery section `settings/SettingList` (cfd717e). Differences from Forge: no drag ghost and no auto-scroll while dragging, and the grip is a dot grid rather than the bold `dots-six-vertical` glyph (all in TODO.md)
- [x] Forge refresh, OS window title bar: `TitleStrip`, the 28 px strip for a window of its own (opaque gradient, 1 px highlight, foot rule, the carved 11.5 px title after the platform's buttons, ellipsized 8 px before the keys); where the window has no frame of its own (`OWN_FRAME`, Linux) the 2 px focus line (accent while focused) and `CaptionKeys` (minimise / maximise on a 22 + 22 px split key, 5 px, the 26 px close key, 5 px pad; or close only); `resize_edge_at` / `ResizeEdge` for the 6 px band along the edges; `TitleBar` for the platform side (traffic-light inset, maximised, double-click), and with the `winit` feature `apply` / `sync` / `press` (macOS places the traffic lights and hands presses to AppKit). Theme `ChromeTheme::title_bar`; gallery section `windows/TitleStrip`. Promoted from agent-ui's `title_bar.rs` / `window_controls.rs` / `window_edges.rs` (359f5f3). Differences from Forge: the strip's outer glow (`0 -2px 7px` accent) is left out, since it falls above the window; the close key is red while the window is focused and shows Phosphor's X, as agent-ui's does, rather than Forge's plain "×"

### Outstanding

- [ ] Check the view's layout against agent-ui's design file ("Agent Desktop v2.dc.html"), not only against agent-ui's code; do it as part of the agent-ui migration
- [ ] agent-ui: replace `preferences_dialog.rs` with the widget (language servers and model prices as custom pages)
- [ ] gameui release with the widget (needs Bart's approval)
- [ ] cross-notifier: wgpu 24 → 30 and the new gameui release
- [ ] cross-notifier: settings rebuilt on the widget (servers and rules as custom pages)
- [ ] agent-ui: use gameui's OS title bar instead of its own copy (`TitleStrip` under its menu bar's keys, `TitleBar` for the window side, `resize_edge_at`). The caption keys' trailing pad becomes 5 px, Forge's, where agent-ui's own copy uses 4

## Why this exists

agent-ui has a good Preferences window: tabs along the top, a list of pages on the left, sections
of settings on the right, a dot on everything that differs from its default, one-click reset, and a
search that reaches every tab. All of it lives in agent-ui's own code
(`agent-ui/crates/desktop/src/preferences_dialog.rs`, about 1600 lines, plus the schema in
`preferences.rs`). gameui itself only has `SettingsForm` (`crates/core/src/widgets/settings.rs`): a
single flat list of sections with toggles, sliders, dropdowns, key bindings and buttons. It has no
tabs, pages, search, defaults or reset.

So every app that wants the nice window has to copy agent-ui. cross-notifier is the next one: its
settings window is a hand-built form. Tabbed settings are also the normal shape of a game's options
screen, where L1/R1 on a gamepad flips between tabs. This doc is the contract for moving that window
into gameui as a widget you feed a schema ("add properties in tabs/subtabs and it shows up like
that"), with gamepad tab switching, and then moving agent-ui and cross-notifier onto it.

## Goals

- Describe settings once, as data: tabs, pages, sections, settings. The widget draws the rest.
- Keep agent-ui's behaviour: changed dots on settings, pages and tabs; per-setting reset; Restore
  Defaults per page; cross-tab search with match counts; footer with the changed count.
- Gamepad: L1/R1 switch tabs, d-pad and A/B do the rest, with no mouse needed.
- Keyboard: Ctrl+Tab / Ctrl+Shift+Tab switch tabs, the same intent as L1/R1.
- Values stay plain data the app saves however it likes (TOML in agent-ui, JSON in cross-notifier).
- Pages the schema can't describe (lists of servers, price tables) plug in as custom pages.
- Themeable through the normal style keys; looks right under `Theme::forge()`.
- One settings widget in the library. Today's `SettingsForm` becomes the one-tab case: a schema with a
  single tab draws no tab strip, and a tab with a single page draws no nav column (decided
  2026-11-30, open question 2).

  > **2026-11-30 update:** the nav column hides only when the whole schema has one page. A one-page
  > tab beside other tabs keeps it, because the search field lives at the top of that column and
  > search has to stay in reach. See c1e308b.

## Non-goals

- Saving to disk. The widget reports changes; the app writes its own file or syncs its own server.
- Undo history for settings.
- Validation beyond ranges (min/max/step). Anything more is the app's job, shown through the
  "unavailable" text or a custom page.

## Domain model

### What exists today

- `SettingsForm` / `SettingsSpec` / `SettingValue` in `crates/core/src/widgets/settings.rs`. Values
  are a `Vec<SettingValue>` the caller owns, indexed by field order.
- Building blocks agent-ui's window already uses, all in gameui: `Window`/`WindowState`,
  `DockPanel` + `DockTab::dirty()` (the tab strip with dots; `DockSide::Bottom` puts its header row at the top of the panel), `SpanTabs`, `ScrollView`,
  `SearchField`, `LayerStack::push_modal`, and `UiContext` verbs (`text_input_with`, `toggle`,
  `number_input`, `slider`, `dropdown`, `button`, `enabled_scope`).
- Gamepad input in `crates/core/src/nav.rs`: `GamepadNav` is filled by the game, and `map_gamepad`
  turns it into `NavInput` intents. Today the shoulders mean focus next/previous
  (`nav.rs:183-184`), the same as Tab and Shift+Tab. Nothing in agent-ui uses a gamepad.

### New: tab-switch intents

L1/R1 can't mean both "next widget" and "next tab". The plan:

- Add `tab_next` and `tab_prev` to `NavInput`.
- `map_gamepad` sets them from the right and left shoulders, and the shoulders stop setting
  `next`/`prev`. On a gamepad the d-pad already moves focus (with `ArrowFocusNav`), so nothing
  is lost.
- `map_keyboard` sets them from Ctrl+Tab and Ctrl+Shift+Tab. A plain Tab still means next/prev.
  Ctrl+Tab stops meaning next.
- Any tabbed widget can read them: `SettingsWindow`, and later `DockPanel`, `Tabs`, `DocTabs`.

This is a breaking change to `NavInput` and to what the shoulders do (the test
`gamepad_shoulders_cycle_focus` changes). See open question 1.

### New: the schema

Modelled on agent-ui's `preferences.rs`, owned by the caller and usually `static`:

```rust
pub struct SettingsTab { pub id: &'static str, pub label: &'static str, pub pages: &'static [SettingsPage] }
pub struct SettingsPage {
    pub id: &'static str, pub label: &'static str, pub glyph: Option<&'static str>,
    pub sections: &'static [SettingsSection],
    pub custom: Option<u32>,          // caller's tag: draw this page yourself
}
pub struct SettingsSection { pub title: &'static str, pub settings: &'static [Setting] }
pub struct Setting {
    pub key: &'static str,            // "appearance.font_size", unique across the schema
    pub label: &'static str,
    pub kind: SettingKind,
    pub default: SettingDefault,
    pub description: &'static str,
    pub keywords: &'static [&'static str],   // extra search words
}
pub enum SettingKind {
    Text { placeholder: &'static str, mono: bool },
    Toggle,
    Number { min: f64, max: f64, step: f64, unit: &'static str },
    Slider { min: f64, max: f64, unit: &'static str },
    Choice(&'static [(&'static str, &'static str)]),   // (value, label), drawn as SpanTabs
    Dropdown(&'static [(&'static str, &'static str)]),
    DropdownDynamic(u32),   // options asked from the caller each frame (agent-ui's provider list)
    Binding,                // rebindable control, from SettingsForm
    Action,                 // a button row with no value, from SettingsForm
}
```

> **2026-11-30 update:** shipped with a few changes (c1e308b). The types take a lifetime
> (`SettingsSchema<'a>`) instead of requiring `'static`, and are built with `const fn`s
> (`Setting::toggle(...)`, `.describe(...)`, `.keywords(...)`) so a schema can still be a
> `static`. Options are `SettingOption { value, label }` rather than tuples. `DropdownDynamic` is
> `SettingKind::DropdownFrom(tag)`. An action carries its button's caption
> (`Setting::action(key, label, caption)`). A custom page is `SettingsPage::custom(id, label, tag)`.

Agent-ui-specific fields (`unbuilt`, `kept: File | Server`) don't move. They become two caller hooks:

- "is this setting unavailable, and why" draws the greyed label and caption;
- "footer note" supplies text such as "saved to …" or "kept on the server".

### New: values

```rust
pub enum SettingValueRef { Text(String), Flag(bool), Number(f64), Binding(Binding) }
pub struct SettingsValues { /* key -> value, only non-defaults */ }
```

> **2026-11-30 update:** the value enum is `SettingValue` (`Text`, `Flag`, `Number`, `Binding`),
> reusing the old form's name for the new type. `SettingsValues::new(schema)` keeps the schema,
> so reads (`flag`, `text`, `number`, `binding`) need no schema argument, and `set` refuses a
> value the schema doesn't allow. The keys `draw` reports are `&'a str` borrowed from the schema.

It has `value(schema, key)`, `set` (setting a value back to its default removes it), `reset`,
`reset_page`, `is_changed`, `changed_on(page)` and `changed_in(tab)`, plus iteration over the
changed entries so the app can serialize them. This is what agent-ui's `Preferences` already does,
minus file I/O. The widget's `draw` returns a list of the keys that changed this frame. The app
saves on change.

### New: the widget

`SettingsWindow` and `SettingsWindowState` (the open tab, open page per tab, search query, scroll,
window position) work the same way as agent-ui's `PreferencesDialog::draw`. They take the layer
stack, schema, values, a hooks object (custom pages, dynamic options, unavailable, footer note),
theme and input, and return what changed. They keep agent-ui's layout constants and colours, moved
onto style keys so the Forge and default themes both work. There are also three entry points:
`open`, `show_page(tab, page)` and `show_search`.

> **2026-11-30 update:** shipped as two widgets (c1e308b). `SettingsView` draws the tabs, pages
> and footer into any rect, so an app can embed it (a game's options screen). `SettingsWindow`
> hosts a view in a resizable `Window` over a scrim, sized 760×520 by default with a 560×380
> minimum, and closes on its close key or when the view asks to close. Both draw through a
> `SettingsFrame` (list, input, `UiState`, theme, optional layer, optional raw `GamepadNav`); the
> raw pad is needed because a binding listens for the pad button itself, which `map_gamepad` has
> already turned into intents. The hooks are one trait, `SettingsHooks`, whose methods all
> default to doing nothing. The Restore Defaults key is at least the design's 108 px, and wider
> when the theme's text needs it (Overlay's larger type truncated the label).

### Gamepad and keyboard behaviour

- `tab_next` / `tab_prev` move to the next or previous tab and wrap around. Each tab remembers its
  page. During a search, L1/R1 leave the search and go back to the last tab.
- The d-pad up and down moves through the nav list and the rows. Left and right move between the nav
  column and the page, and change a focused slider, number or choice.
- A presses the focused control, and on a nav row it opens that page. B closes an open dropdown
  first, then the window.

> **2026-11-30 update:** as built (c1e308b), right from a changed setting's control also reaches
> its reset key. B in the page steps back to the page list first, and only B on the list asks to
> close. A binding waiting for a key takes the whole frame: any key or pad button becomes the
> binding, including B, and only Escape cancels. The view claims that Escape so it neither closes
> the window nor blurs focus. While focused, a `NumberInput` now takes a value changed from outside
> (a pad step or a reset) instead of keeping its stale text.

## Phasing

1. **Intents.** `tab_next` and `tab_prev` in `nav.rs`, with tests. This ships on its own.
2. **Schema and values.** Pure logic, test-first: defaults, sparse set/reset, changed counts,
   search matching (label, description, keywords).
3. **Widget.** This includes folding `SettingsForm` in. Its only user is `tests/menu_gallery.rs`,
   which moves to the new widget. Built in gameui by porting agent-ui's dialog piece by piece, with screenshot tests
   and a gallery entry. Its layout is checked against agent-ui's design file ("Agent Desktop
   v2.dc.html" in the Agent UI Claude Design project), not only against agent-ui's code.
4. **agent-ui migration.** `preferences.rs` keeps its file and server sync but uses the gameui
   schema and values. `preferences_dialog.rs` shrinks to hooks plus the two custom pages. agent-ui
   builds against the local gameui path, so this can land before a release.
5. **Release.** Only with Bart's approval.
6. **cross-notifier.** First the wgpu 24 → 30 upgrade to match gameui main, then the settings
   window on the widget. The plain fields become schema settings. Servers, rules and calendar
   accounts become custom pages.

## Forge refresh (2026-12-10)

cross-notifier's settings design (the Forge redesign canvas, `Settings.dc.html`) is drawn with the
current Forge `SettingsPanel`, which has moved on from what c1e308b ported. Bart decided
(2026-12-10) that the missing pieces go into gameui, not into cross-notifier, and that
cross-notifier builds against a gameui commit until a release is approved.

What the current Forge components do (`components/settings/*.jsx` in the Forge design system),
and what changes here:

- **Section header** (`SettingSection`): 28 px tall, 10 px above it, bottom edge
  `inset 0 -1px 0 rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.03)`, mono 9 px capitals with
  0.16 em tracking in the glyph ink. An optional count follows the title in the caption ink, an
  optional key sits at the right (an 18 px key gets 5 px clear above and below), and an optional
  description under the strip (padding 7 / 0 / 4, 10.5 px, line height 1.45, muted). Today's
  strip is 21 px with a hairline and none of the extras.
- **Page list row**: 22 px, the open row raised (white 0.13 → 0.05 gradient, 1 px
  `rgba(0,0,0,0.5)` border, the active-tab inset), the glyph an icon 11 px wide. A page may report
  its own badge ("1 down", "1 problem") in a tone, which wins over its changed count:
  changed = dirty accent, match = match accent, danger = danger hint, warn = soft warning ink,
  muted = muted ink. Today the changed count is in the caption ink.
- **Setting row**: as today, plus the changed dot's glow and the whole row at 0.45 opacity while
  it is unavailable.
- **Path setting**: a mono text field and a "…" key (padding 0 7 px, 4 px gap). gameui has no
  native file picker, so the key reports the setting's key and the app opens its own.
  > **2026-12-11 update:** the key's tooltip ("Choose file…" / "Choose folder…") shows on hover
  > and while the key holds visible keyboard or gamepad focus. The design gives the text as the
  > key's `title`; gameui shows it with Forge's Tooltip (no delay, above the key), which the host
  > paints with `SettingsState::draw_tooltip_layer`. `SettingsHooks::can_browse` turns the
  > key off for an app with no file system: drawn disabled, skipped by a gamepad, tooltip "No file
  > system connected". See 6278847, b5f1f2f.
- **`SettingStatus`**: a 6 px dot, a mono 10 px state word in the tone's ink (ok / idle /
  running: muted, waiting: soft warning, error: danger hint, off: caption), and the detail in the
  muted ink at 10.5 px on 14 px lines, wrapping under itself.
- **`SettingField`**: a 92 px label column, 10 px between columns and rows; the label 11 px in the
  row ink 4 px down; under the control an error (danger hint) or else a hint (muted), 10.5 px.
- **`SettingList`**: collapsed rows are a grid of an optional 12 px grip, an optional 16 px number,
  the app's summary, and a 17 px pencil key, 8 px apart, padded 7 px, over a
  `rgba(0,0,0,0.35)` rule; a double-click edits. The row being edited becomes a well (6 px
  margin, well fill, border and inset) with a 24 px header (number, mono capitals title, up and
  down keys when reorderable), the `SettingField` grid (padding 10 / 10 / 12 / 9), and a footer
  (padding 6 / 6 / 6 / 9 on `rgba(0,0,0,0.18)`) with a ghost Remove key, a right-aligned mono
  caption note, and a Done button. Dragging shows a 2 px accent drop line with a glow.

How it fits the widget:

- A page may have sections and a custom tag at once: the sections draw first, then the custom rows.
  Restore Defaults then covers both. (Rules is "Apply rules" plus the rule list; Calendar is two
  sections plus a warning.)
- New hooks: `hidden(setting)` drops a setting from its page and from search (Calendar shows File,
  URL or Endpoint depending on the source); `page_badge(page)` gives a page's own badge.
- The list, field and status pieces are building blocks a custom page plans and draws itself:
  each list item is one custom row, and the open editor is one taller row.
- The OS title bar is not settings-specific. It goes in as its own module so agent-ui and
  cross-notifier share one copy; the platform parts (traffic lights, window drag, edges) sit
  behind the `winit` feature, and the strip's drawing is plain gameui.

## Open questions for review

1. **Shoulder buttons.** Options:
   - (a) Shoulders only switch tabs. This is the recommendation: it matches most games, and the
     d-pad covers focus.
   - (b) Shoulders switch tabs only while a tabbed widget is open, and cycle focus otherwise. This
     keeps old behaviour elsewhere but makes the meaning depend on what's open.
   - (c) Leave `map_gamepad` alone and have the settings window read the raw shoulders. This isn't
     breaking, but other tabbed widgets can't share it.

   > **2026-11-30, Bart:** (a). The shoulders only switch tabs.
2. **SettingsForm.** Keep both widgets, or fold `SettingsForm` into the new window as a single-page,
   tab-less case (and move key binding rows over)? Folding them gives one settings widget in the
   library but is more work and breaks `SettingsForm` users.

   > **2026-11-30, Bart:** fold it in. Today's form is the new widget with a single tab, which
   > draws no tab strip.
3. **Who owns values.** The plan has gameui provide `SettingsValues`, a sparse map keyed by string.
   The alternative is a trait the app implements over its own storage. A trait is more flexible,
   but every app writes the same sparse-map code again.

   > **2026-11-30, Bart:** gameui's sparse map.
4. **Migrate agent-ui too?** Doing so proves the widget against the real thing, and it is the
   natural first user. Skipping it leaves two copies of the same window.

   > **2026-11-30, Bart:** yes, migrate agent-ui.
5. **Release and versions.** Which gameui version carries this, and whether cross-notifier jumps
   straight to it together with the wgpu 30 upgrade.

## References

- `agent-ui/crates/desktop/src/preferences_dialog.rs`: the window being promoted
- `agent-ui/crates/desktop/src/preferences.rs`: its schema and sparse value store
- `agent-ui/docs/design/design-parity.md`: notes that the Preferences window matches its design
- `crates/core/src/widgets/settings.rs`: the old `SettingsForm` (removed in c1e308b)
- `crates/core/src/widgets/settings/`: the schema, values, view and window that replaced it
- `crates/core/src/nav.rs`: navigation intents and the gamepad mapping
- `crates/core/src/widgets/dock_panel.rs`: the tab strip with changed dots
- `cross-notifier/bin/daemon/src/settings.rs`: the cross-notifier form this replaces
