# Settings window

**Status:** In progress
**Last updated:** 2026-11-30 (widget landed in c1e308b)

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

### Outstanding

- [ ] Check the view's layout against agent-ui's design file ("Agent Desktop v2.dc.html"), not only against agent-ui's code; do it as part of the agent-ui migration
- [ ] agent-ui: replace `preferences_dialog.rs` with the widget (language servers and model prices as custom pages)
- [ ] gameui release with the widget (needs Bart's approval)
- [ ] cross-notifier: wgpu 24 → 30 and the new gameui release
- [ ] cross-notifier: settings rebuilt on the widget (servers and rules as custom pages)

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
