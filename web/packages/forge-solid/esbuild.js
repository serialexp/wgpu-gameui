// esbuild support for consumers that link this package from a checkout
// (`link:` in package.json). Plain JavaScript: Node won't strip types from a
// file under node_modules, and esbuild configs are run by Node.
//
// The package's real path is inside wgpu-gameui/web, whose node_modules has a
// solid-js of its own, and esbuild resolves a file's imports from where the
// file really is. Without this plugin a bundle holds two solid-js copies: the
// package's components then see none of the app's reactivity or context.
// Vite needs nothing: vite-plugin-solid dedupes solid-js already.
// See docs/design/forge-web.md, "Consumers".

/**
 * @typedef {{ path: string, importer: string, resolveDir: string, kind: string, pluginData?: unknown }} ResolveArgs
 * @typedef {{ path: string, external: boolean, namespace: string, sideEffects: boolean, suffix: string, errors: unknown[] }} ResolveResult
 * @typedef {{
 *   initialOptions: { absWorkingDir?: string },
 *   resolve(path: string, options: { kind: string, resolveDir: string, pluginData: unknown }): Promise<ResolveResult>,
 *   onResolve(options: { filter: RegExp }, callback: (args: ResolveArgs) => Promise<object | undefined>): void,
 * }} PluginBuild
 */

const MARK = Symbol("forge-solid-dedupe");

/**
 * An esbuild plugin that resolves `solid-js` (and its subpaths) from the
 * app's directory, wherever the importing file lives, so the bundle holds
 * one copy. List it before the Solid plugin.
 *
 * @param {{ packages?: string[], resolveDir?: string }} [options]
 *   `packages`: the packages to dedupe (default `["solid-js"]`).
 *   `resolveDir`: where to resolve them from (default: the build's working
 *   directory).
 * @returns {{ name: string, setup(build: PluginBuild): void }}
 */
export function dedupeSolid(options = {}) {
  const packages = options.packages ?? ["solid-js"];
  const names = packages.map((name) => name.replace(/[.*+?^${}()|[\]\\/]/g, "\\$&")).join("|");
  const filter = new RegExp(`^(?:${names})(?:/|$)`);
  return {
    name: "forge-solid-dedupe",
    setup(build) {
      const resolveDir =
        options.resolveDir ??
        build.initialOptions.absWorkingDir ??
        /** @type {{ process: { cwd(): string } }} */ (/** @type {unknown} */ (globalThis)).process.cwd();
      build.onResolve({ filter }, async (args) => {
        if (args.pluginData === MARK) return undefined;
        const result = await build.resolve(args.path, { kind: args.kind, resolveDir, pluginData: MARK });
        if (result.errors.length > 0) return { errors: result.errors };
        return {
          path: result.path,
          external: result.external,
          namespace: result.namespace,
          sideEffects: result.sideEffects,
          suffix: result.suffix,
        };
      });
    },
  };
}
