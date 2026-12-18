// The web gallery's stories as the coverage index and the gates see them:
// each `gallery/src/stories/**/*.story.tsx` exports `claims`, a literal array
// of the manifest ids it shows, read here with the TypeScript compiler API so
// no story has to run. See docs/design/forge-web.md, "Coverage index".

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import type { CoverageManifest, StoryClaims } from "./coverage-model.ts";
import { STORIES_DIR } from "./paths.ts";

/** The ids `text` (the story file `file`) claims. */
export function storyClaims(file: string, text: string): string[] {
  const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, false, ts.ScriptKind.TSX);
  for (const statement of source.statements) {
    if (!ts.isVariableStatement(statement)) continue;
    const exported = statement.modifiers?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword);
    if (!exported) continue;
    for (const declaration of statement.declarationList.declarations) {
      if (!ts.isIdentifier(declaration.name) || declaration.name.text !== "claims") continue;
      let value = declaration.initializer;
      while (value && (ts.isAsExpression(value) || ts.isSatisfiesExpression(value))) value = value.expression;
      if (!value || !ts.isArrayLiteralExpression(value)) {
        throw new Error(`${file}: \`claims\` must be an array literal of manifest ids`);
      }
      const ids = value.elements.map((element) => {
        if (!ts.isStringLiteral(element)) throw new Error(`${file}: every claim must be a string literal`);
        return element.text;
      });
      if (ids.length === 0) throw new Error(`${file}: a story claims at least one manifest id`);
      if (new Set(ids).size !== ids.length) throw new Error(`${file}: a claim is listed twice`);
      return ids;
    }
  }
  throw new Error(`${file}: no \`export const claims = [...]\``);
}

/** Every story under `dir`, by path relative to it, sorted. */
export function readStories(dir = STORIES_DIR): StoryClaims[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { recursive: true, encoding: "utf8" })
    .map((path) => path.split("\\").join("/"))
    .filter((path) => path.endsWith(".story.tsx"))
    .sort()
    .map((path) => ({ path, claims: storyClaims(path, readFileSync(join(dir, path), "utf8")) }));
}

/** The names `text` (a module such as the package's `src/index.ts`) exports. */
export function exportedNames(file: string, text: string): string[] {
  const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, false, ts.ScriptKind.TS);
  const names: string[] = [];
  for (const statement of source.statements) {
    const exported = ts.canHaveModifiers(statement)
      ? ts.getModifiers(statement)?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword)
      : false;
    if (ts.isExportDeclaration(statement)) {
      if (statement.isTypeOnly) continue;
      if (!statement.exportClause) throw new Error(`${file}: \`export *\` hides what is exported; name the exports`);
      if (ts.isNamedExports(statement.exportClause)) {
        for (const element of statement.exportClause.elements) if (!element.isTypeOnly) names.push(element.name.text);
      }
    } else if (exported && (ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && statement.name) {
      names.push(statement.name.text);
    } else if (exported && ts.isVariableStatement(statement)) {
      for (const declaration of statement.declarationList.declarations) {
        if (ts.isIdentifier(declaration.name)) names.push(declaration.name.text);
      }
    }
  }
  return names;
}

/** Package exports that are manifest components without a story claiming them. */
export function exportsWithoutStories(
  exported: readonly string[],
  stories: readonly StoryClaims[],
  manifest: CoverageManifest,
): string[] {
  const claimed = new Set(stories.flatMap((story) => story.claims));
  return manifest.components
    .filter((component) => exported.includes(component.name) && !claimed.has(component.id))
    .map((component) => `${component.name} (${component.id}) is exported but no story claims it`);
}

/** Claims of ids the manifest doesn't have. */
export function storyProblems(stories: readonly StoryClaims[], manifest: CoverageManifest): string[] {
  const ids = new Set(manifest.components.map((component) => component.id));
  return stories.flatMap((story) =>
    story.claims.filter((id) => !ids.has(id)).map((id) => `${story.path} claims ${id}, which the manifest doesn't have`),
  );
}

/** Manifest ids without both a package export and a story, in manifest order. */
export function unported(
  exported: readonly string[],
  stories: readonly StoryClaims[],
  manifest: CoverageManifest,
): string[] {
  const claimed = new Set(stories.flatMap((story) => story.claims));
  const names = new Set(exported);
  return manifest.components
    .filter((component) => !names.has(component.name) || !claimed.has(component.id))
    .map((component) => component.id);
}

/**
 * The completion gate: `pending` (web/pending.json's list) must be exactly the
 * unported ids, in manifest order. A port removes its id; nothing else may
 * add one, short of a snapshot refresh bringing a new component.
 */
export function pendingProblems(pending: readonly string[], unportedIds: readonly string[]): string[] {
  const problems: string[] = [];
  const want = new Set(unportedIds);
  const have = new Set(pending);
  for (const id of pending) {
    if (!want.has(id)) problems.push(`${id} has an export and a story: remove it from web/pending.json`);
  }
  for (const id of unportedIds) {
    if (!have.has(id)) problems.push(`${id} has no export or no story, and web/pending.json doesn't list it`);
  }
  if (problems.length === 0 && pending.join("\n") !== unportedIds.join("\n")) {
    problems.push("web/pending.json must list its ids once each, in manifest order");
  }
  return problems;
}
