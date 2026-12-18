# Consumer smoke fixtures

Two clean consumers of `@aeolun/forge-solid`, each under the bundler config
of an app that will use it. `consumers.test.ts` (the `consumers` project of
`pnpm test`) wipes each one's `node_modules/` and `dist/`, installs it from
its lockfile, builds it, serves the result and renders it in Chromium.

- `consumer-vite/`: agent-ui/web's Vite 8 config (`vite-plugin-solid`), plus
  `optimizeDeps.exclude` for the package. Checked built and on the dev server.
- `consumer-esbuild/`: Modeller Studio's esbuild config (`esbuild-plugin-solid`,
  `.css` loaded as text), plus `dedupeSolid()` from
  `@aeolun/forge-solid/esbuild` and the package's `assets/` copied beside the
  bundle for the CSS strings of `@aeolun/forge-solid/css`.

Both link the package with `link:`, as the real apps do, so the package
resolves `solid-js` from `web/node_modules`, not the app's. The test checks
the bundle holds one `solid-js` (Vite's module list, esbuild's metafile), and
on the page that the package's context and the app's signals reach each
other, the fonts, icons and cursors load, Overlay switches in, and nothing
fails or warns.

Each fixture has its own `pnpm-workspace.yaml`, so it installs as its own
root, apart from `web/`'s workspace. The page source is kept the same in
both (except how the CSS arrives) and can't be shared: a file outside a
fixture would resolve its own `solid-js`.

After changing a fixture's dependencies, run `pnpm install` in it to update
its lockfile.
