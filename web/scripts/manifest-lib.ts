// The shared manifest: every Forge component, as both galleries count them.
// Parsed from the upstream sources with the TypeScript compiler API and
// cross-checked against the DS's own `components/index.d.ts`.
// See "Manifest" in docs/design/forge-web.md.
import { readFileSync } from "node:fs";
import { basename, join } from "node:path";
import ts from "typescript";
import { listFiles, readSnapshot, sha256 } from "./snapshot.ts";

export interface ManifestCategory {
  /** The DS folder under `components/`, e.g. `keys`. */
  id: string;
  /** The display name, e.g. `Keys`, `HUD`. */
  name: string;
}

export interface ManifestComponent {
  /** `<category>/<Name>`: stable across refreshes. */
  id: string;
  /** The exported component. */
  name: string;
  /** The DS folder it lives in. */
  category: string;
  /** Its upstream file, relative to `forge/upstream/`. */
  source: string;
  /** The sha256 of that file: a refresh that changes it shows in the manifest's diff. */
  sourceHash: string;
}

export interface Manifest {
  /** The snapshot version the manifest was generated from. */
  snapshot: string;
  /** The sha256 of `categories` and `components`, as JSON. The Rust gallery's
   *  `coverage.json` carries it, so a stale report can be told from a current one. */
  digest: string;
  categories: ManifestCategory[];
  components: ManifestComponent[];
}

/** Display names that are not just the folder name capitalised. */
const CATEGORY_NAMES: Record<string, string> = { hud: "HUD" };

/**
 * PascalCase exports of component files that are not components, each with
 * the reason. Every entry must still exist upstream, so the list cannot go
 * stale. (Exports of helper files, the lowercase-named ones like
 * `fileKit.jsx` and `chartKit.js`, are never components and need no entry.)
 */
export const EXCLUDE: Record<string, string> = {
  "cursor/ForgeCursors": "an object of cursor data and helpers (names, groups, hotspot, css, url), not a component",
  "settings/SettingsHost": "a React context SettingsPanel provides to its rows, not a component",
  "viewport/HudGlassStyle": "the HUD glass style object, exported so the bundle's namespace can reach it",
  "data/LineSwatch": "LineChart's legend swatch; used only by LineChart, and ported with it",
  "media/VolGlyph": "the volume icon AudioPlayer and VideoPlayer share; ported with AudioPlayer",
};

/** `Key`, `HudBar`, `AppBar`: starts upper-case and is not an UPPER_CASE constant. */
export const isPascalCase = (name: string) => /^[A-Z][A-Za-z0-9]*$/.test(name) && /[a-z]/.test(name);

/** A component file is named after its component (`Key.jsx`); helper files are not (`focus.js`). */
export const isComponentFile = (path: string) => /^[A-Z]/.test(basename(path)) && /\.jsx?$/.test(path);

export interface SourceExport {
  name: string;
  /** Whether the binding is a function (or a class, `forwardRef`, `memo`): a component candidate. */
  isFunction: boolean;
}

const hasModifier = (node: ts.Node, kind: ts.SyntaxKind) =>
  ts.canHaveModifiers(node) && (ts.getModifiers(node) ?? []).some((m) => m.kind === kind);

/** Whether `expr` makes a function: a function or arrow, or React's `forwardRef`/`memo` of one. */
function isFunctionValue(expr: ts.Expression | undefined): boolean {
  if (!expr) return false;
  while (ts.isParenthesizedExpression(expr) || ts.isAsExpression(expr)) expr = expr.expression;
  if (ts.isArrowFunction(expr) || ts.isFunctionExpression(expr) || ts.isClassExpression(expr)) return true;
  if (ts.isCallExpression(expr)) {
    const callee = expr.expression;
    const name = ts.isIdentifier(callee)
      ? callee.text
      : ts.isPropertyAccessExpression(callee)
        ? callee.name.text
        : "";
    return (name === "forwardRef" || name === "memo") && isFunctionValue(expr.arguments[0]);
  }
  return false;
}

/** Every binding `path` exports, whatever the export form. */
export function sourceExports(path: string, text: string): SourceExport[] {
  const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.JSX);
  // Top-level declarations by name, so `export { X }` and `export default X` resolve.
  const local = new Map<string, boolean>();
  for (const statement of file.statements) {
    if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && statement.name) {
      local.set(statement.name.text, true);
    } else if (ts.isVariableStatement(statement)) {
      for (const decl of statement.declarationList.declarations) {
        if (ts.isIdentifier(decl.name)) local.set(decl.name.text, isFunctionValue(decl.initializer));
      }
    }
  }
  const resolveLocal = (name: string) => {
    const isFunction = local.get(name);
    if (isFunction === undefined) throw new Error(`${path}: exports \`${name}\`, which it does not declare`);
    return isFunction;
  };

  const out: SourceExport[] = [];
  for (const statement of file.statements) {
    const exported = hasModifier(statement, ts.SyntaxKind.ExportKeyword);
    if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && exported) {
      if (!statement.name) throw new Error(`${path}: an anonymous default export has no component name`);
      out.push({ name: statement.name.text, isFunction: true });
    } else if (ts.isVariableStatement(statement) && exported) {
      for (const decl of statement.declarationList.declarations) {
        if (!ts.isIdentifier(decl.name)) throw new Error(`${path}: destructured exports are not supported`);
        out.push({ name: decl.name.text, isFunction: isFunctionValue(decl.initializer) });
      }
    } else if (ts.isExportDeclaration(statement)) {
      if (statement.moduleSpecifier) throw new Error(`${path}: re-exports are not supported`);
      const clause = statement.exportClause;
      if (!clause || !ts.isNamedExports(clause)) throw new Error(`${path}: unsupported export form`);
      for (const spec of clause.elements) {
        out.push({ name: spec.name.text, isFunction: resolveLocal((spec.propertyName ?? spec.name).text) });
      }
    } else if (ts.isExportAssignment(statement)) {
      if (!ts.isIdentifier(statement.expression)) throw new Error(`${path}: \`export default\` of an expression`);
      out.push({ name: statement.expression.text, isFunction: resolveLocal(statement.expression.text) });
    }
  }
  return out;
}

/**
 * The PascalCase names `components/index.d.ts` declares, each with the
 * source file its doc comment names (`/** From components/keys/Key.jsx. *\/`).
 */
export function indexDeclarations(text: string): { name: string; source: string }[] {
  const out: { name: string; source: string }[] = [];
  let source: string | undefined;
  for (const line of text.split("\n")) {
    const from = /^\/\*\* From (components\/[\w/]+\.jsx?)\b/.exec(line);
    if (from) source = from[1];
    const decl = /^export declare (?:function|const|class) (\w+)/.exec(line);
    if (decl && isPascalCase(decl[1])) {
      if (!source) throw new Error(`index.d.ts: \`${decl[1]}\` has no "From components/…" comment before it`);
      out.push({ name: decl[1], source });
    }
  }
  return out;
}

const categoryName = (id: string) => CATEGORY_NAMES[id] ?? id[0].toUpperCase() + id.slice(1);

/** Build the manifest from the snapshot in `upstreamDir`. Throws on any disagreement. */
export function buildManifest(upstreamDir: string): Manifest {
  const { version } = readSnapshot(upstreamDir);
  const problems: string[] = [];
  const sources = listFiles(upstreamDir).filter((path) => path.startsWith("components/") && isComponentFile(path));

  const exportedBy = new Map<string, string>(); // `source:name` → source, every PascalCase export
  const components: ManifestComponent[] = [];
  const excludedSeen = new Set<string>();
  for (const source of sources) {
    const parts = source.split("/");
    if (parts.length !== 3) {
      problems.push(`${source}: a component file must sit in components/<category>/`);
      continue;
    }
    const category = parts[1];
    const bytes = readFileSync(join(upstreamDir, source));
    for (const { name, isFunction } of sourceExports(source, bytes.toString("utf8"))) {
      if (!isPascalCase(name)) continue;
      exportedBy.set(`${source}:${name}`, source);
      const id = `${category}/${name}`;
      if (id in EXCLUDE) {
        excludedSeen.add(id);
        continue;
      }
      if (!isFunction) {
        problems.push(`${source}: \`${name}\` is not a function; add "${id}" to EXCLUDE with a reason`);
        continue;
      }
      components.push({ id, name, category, source, sourceHash: sha256(bytes) });
    }
  }

  // Two-way cross-check against the DS's own inventory.
  const declared = indexDeclarations(readFileSync(join(upstreamDir, "components/index.d.ts"), "utf8")).filter(
    ({ source }) => isComponentFile(source),
  );
  const declaredKeys = new Set(declared.map(({ name, source }) => `${source}:${name}`));
  for (const key of declaredKeys) {
    if (!exportedBy.has(key)) problems.push(`index.d.ts declares ${key}, which the sources do not export`);
  }
  for (const key of exportedBy.keys()) {
    if (!declaredKeys.has(key)) problems.push(`the sources export ${key}, which index.d.ts does not declare`);
  }
  for (const id of Object.keys(EXCLUDE)) {
    if (!excludedSeen.has(id)) problems.push(`EXCLUDE lists ${id}, which no component file exports`);
  }
  const ids = new Set<string>();
  for (const { id } of components) {
    if (ids.has(id)) problems.push(`two components have the id ${id}`);
    ids.add(id);
  }
  if (problems.length > 0) throw new Error(`forge manifest:\n  ${problems.join("\n  ")}`);

  components.sort((a, b) => (a.category === b.category ? cmp(a.name, b.name) : cmp(a.category, b.category)));
  const categories = [...new Set(components.map((c) => c.category))]
    .sort(cmp)
    .map((id) => ({ id, name: categoryName(id) }));
  const digest = sha256(JSON.stringify({ categories, components }));
  return { snapshot: version, digest, categories, components };
}

/** Code-point order, independent of the locale. */
const cmp = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export const serializeManifest = (manifest: Manifest) => JSON.stringify(manifest, null, 2) + "\n";
