In-app file dialog. Use it instead of the OS picker so the theme, keys and behaviour match on every platform. The caller owns the filesystem; the dialog owns navigation.

```jsx
<FileDialog mode="open" title="Open level" rootLabel="forge" initialPath={["levels"]} accept={["lvl", "prefab"]}
  fs={path => cache.get(path.join("/")) ?? (load(path), null)}
  places={[{ label: "Project", path: [], glyph: "◆" }, { label: "Levels", path: ["levels"] }]}
  favourites={favs} onFavouritesChange={saveFavs} recent={recentFiles}
  onConfirm={({ path, name }) => openLevel([...path, name])} onCancel={close} />
<FileDialog mode="save" saveExt="lvl" defaultName="untitled.lvl" … onCreateFolder={mkdir} />
<FileDialog mode="folder" title="Export to" … />
```

Behaviour
- Places is one list: Recent files (if `recent`), the app's fixed places, a rule, then ★ favourites. ☆ in the toolbar pins the current folder (disabled on a fixed place); hover a favourite for × to unpin. Persist via onFavouritesChange.
- Folders sort first; double-click / Enter goes in. ⌫ or ⌘↑ goes up, ⌥←/⌥→ history, type-ahead jumps.
- Path: click a crumb to jump; click empty space in the well, ⌘L or / to type a path. A bad path keeps the field open with the error inline.
- Type filter: only accepted types present in this folder. 1 type = caption, 2–3 = latching chips, >3 = top 3 by count + "+N" that expands the chips inline. Never a dropdown.
- Non-accepted files are not listed; the empty state says how many were skipped. Folder mode lists files dimmed, for context.
- Save: name well is focused with the base name selected; extension is shown as a suffix and appended. An existing name turns the primary into a danger "Replace" with a warning; there's no second dialog.
- New folder: inline row in rename mode; Enter creates via onCreateFolder, Esc cancels, duplicate names are flagged inline.
- Esc backs out one layer: path edit → new folder → dialog.
- Preview: thumb or glyph, name, kind / size / modified + entry.info rows. With nothing selected it summarises the folder.
