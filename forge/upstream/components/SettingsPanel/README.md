Settings window body, built from a typed schema. Put it in a FloatingWindow or Modal, or dock it as a tab.

```jsx
<SettingsPanel file="~/.forge/editor.toml" values={values} onChange={(k, v) => setValues({ ...values, [k]: v })}
  schema={[{ id: "editor", label: "Editor", pages: [{ id: "viewport", label: "Viewport", glyph: "◳", sections: [
    { title: "Camera", settings: [{ key: "viewport.fov", label: "Field of View", type: "slider", min: 30, max: 120, precision: 0, unit: "°", default: 60 }] },
  ] }] }]} />
```

- **Two levels of tabs.** Top-level tabs (for example Editor, Project, Keymap) reuse the `DockPanel` header. Pages are vertical tabs in a 158px nav column. The active page gets the same raised tab face as the header tabs, and ↑/↓ moves between pages. Each page remembers its own selection per tab.
- **Page layout.** A 11.5px semibold title with a *Restore Defaults* ghost key that resets that page only. Sections have mono caps headers (not collapsible), all 28px tall with 10px above — the same for page sections and search result groups. Put small keys in `section.action` (an 18px-tall key — `faceStyle={{ height: "18px" }}` for text, or `size={18}` for an icon-only square key with a `title` — gets 5px clear above and below; never attach it to the divider); rows are `SettingRow`s.
- **Changed markers.** A setting that differs from its default gets an accent dot. The page tab shows how many changed, the top tab shows a dot, and the footer shows the total.
- **Search.** It covers labels, descriptions, keywords and keys across *every* tab. While searching, the nav lists the matching pages with hit counts, the top tabs deselect, and the results are grouped as "Tab › Page". Picking a page clears the search and jumps there.
- **No Apply step.** Values commit as you change them. The footer names the file they save to.
- **Custom pages.** A page whose content is not typed rows — an ordered list of servers, rules or language servers, a status readout — sets `content` (a node, or `ctx => node`) instead of `sections`. It keeps the window's title row and reports itself: `changed` (counts toward the page, tab dot and footer), `onRestore` (shows *Restore Defaults*), `badge` + `badgeTone` (a word in place of the count, e.g. *1 down* in danger), `search(q, ctx)` returning `{ count, content }` for its hits, `keywords` to match the page itself, and `file` for the footer while it is open (*kept on server leviticus · ~/.config/agent-ui/server.toml*). Build the body from `SettingSection` + `SettingList`; `ctx.go(tab, page)` jumps from a search hit to the page.
- **In a window.** `frameless` fills the parent with no border or shadow — put it in a `FloatingWindow` with `flush`, or straight under an OS title bar. `page` / `onPage` make the page per tab controlled, `query` / `onQuery` the search. A custom page whose Restore Defaults resets only part of it sets `restoreOff` and `restoreTitle` (*Turns every built-in back on. Your servers are kept.*).
- Keep a top tab to 8 pages or fewer and a page to about 12 rows. Split rather than scroll forever.
