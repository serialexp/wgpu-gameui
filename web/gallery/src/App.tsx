// The gallery: one section per manifest component, filed by category, and
// the coverage page. See docs/design/forge-web.md, "Coverage index".
import { density, theme } from "@aeolun/forge-solid";
import { createMemo, ErrorBoundary, For, Match, Show, Switch } from "solid-js";
import { Dynamic } from "solid-js/web";
import { coverage, describeRun, type RustCell, type WebCell } from "../../scripts/coverage-model.ts";
import { manifest } from "./manifest.ts";
import { gallery, showView } from "./state.ts";
import { chooseDensity, chooseTheme, DENSITIES, THEMES } from "./themes.ts";

function storiesFor(id: string) {
  return gallery.stories.filter((story) => story.claims.includes(id));
}

function Bar() {
  return (
    <header class="gallery-bar">
      <span class="gallery-brand">Forge · web</span>
      <nav class="gallery-views" aria-label="View">
        <button type="button" aria-pressed={gallery.view === "gallery"} onClick={() => showView("gallery")}>
          Gallery
        </button>
        <button type="button" aria-pressed={gallery.view === "coverage"} onClick={() => showView("coverage")}>
          Coverage
        </button>
      </nav>
      <label class="gallery-choice">
        Theme
        <select name="theme" onInput={(event) => chooseTheme(event.currentTarget.value)}>
          <For each={THEMES}>
            {(option) => (
              <option value={option.slug} selected={option.slug === theme()}>
                {option.label}
              </option>
            )}
          </For>
        </select>
      </label>
      <label class="gallery-choice">
        Density
        <select
          name="density"
          onInput={(event) => chooseDensity(event.currentTarget.value as (typeof DENSITIES)[number]["value"])}
        >
          <For each={DENSITIES}>
            {(option) => (
              <option value={option.value} selected={option.value === density()}>
                {option.label}
              </option>
            )}
          </For>
        </select>
      </label>
    </header>
  );
}

function ComponentSection(props: { id: string; name: string; source: string }) {
  const stories = () => storiesFor(props.id);
  return (
    <section class="gallery-component" id={props.id} data-component={props.id}>
      <header>
        <h3>{props.name}</h3>
        <code>{props.source}</code>
      </header>
      <Show when={stories().length > 0} fallback={<p class="gallery-pending">Not ported yet</p>}>
        <For each={stories()}>
          {(story) => (
            <div class="gallery-story" data-story={story.path}>
              <ErrorBoundary fallback={(error) => <pre class="gallery-error">{String(error)}</pre>}>
                <Dynamic component={story.Story} />
              </ErrorBoundary>
            </div>
          )}
        </For>
      </Show>
    </section>
  );
}

function GalleryPage() {
  const components = (category: string) => manifest.components.filter((c) => c.category === category);
  const ported = (category: string) => components(category).filter((c) => storiesFor(c.id).length > 0).length;
  return (
    <div class="gallery-body">
      <nav class="gallery-nav" aria-label="Categories">
        <For each={manifest.categories}>
          {(category) => (
            <a href={`#${category.id}`}>
              {category.name}
              <span>
                {ported(category.id)}/{components(category.id).length}
              </span>
            </a>
          )}
        </For>
      </nav>
      <main class="gallery-main">
        <For each={manifest.categories}>
          {(category) => (
            <section class="gallery-category" id={category.id} data-category={category.id}>
              <h2>{category.name}</h2>
              <For each={components(category.id)}>
                {(component) => <ComponentSection id={component.id} name={component.name} source={component.source} />}
              </For>
            </section>
          )}
        </For>
      </main>
    </div>
  );
}

function RustState(props: { cell: RustCell }) {
  return (
    <Switch>
      <Match when={props.cell.state === "covered" && props.cell}>
        {(cell) => (
          <span class="coverage-covered">
            covered
            <For each={cell().images}>
              {(image) => (
                <a href={`rust/${image}`} target="_blank" rel="noreferrer">
                  {image.split("/")[0]}
                </a>
              )}
            </For>
          </span>
        )}
      </Match>
      <Match when={props.cell.state === "missing"}>
        <span class="coverage-missing">missing</span>
      </Match>
      <Match when={props.cell.state === "no-report"}>
        <span class="coverage-unknown">no report</span>
      </Match>
    </Switch>
  );
}

function WebState(props: { cell: WebCell }) {
  return (
    <Show when={props.cell.state === "covered"} fallback={<span class="coverage-missing">missing</span>}>
      <span class="coverage-covered">covered</span>
    </Show>
  );
}

function CoveragePage() {
  const result = createMemo(() => {
    const rust = gallery.rust;
    return coverage(
      manifest,
      rust.state === "loaded" ? rust.report : undefined,
      rust.state === "loaded" ? rust.modified : undefined,
      gallery.stories,
      rust.state === "absent" ? rust.reason : "loading",
    );
  });
  const totals = () => result().totals;
  return (
    <main class="coverage">
      <div class="coverage-panel">
        <p class="coverage-run" data-run={result().run.kind}>
          {describeRun(result().run)}
        </p>
        <p class="coverage-totals">
          wgpu {totals().wgpu === undefined ? "no report" : `${totals().wgpu}/${totals().components}`}, web{" "}
          {totals().web}/{totals().components}
        </p>
        <table>
          <thead>
            <tr>
              <th>Component</th>
              <th>Category</th>
              <th>wgpu</th>
              <th>web</th>
            </tr>
          </thead>
          <tbody>
            <For each={result().rows}>
              {(row) => (
                <tr data-id={row.id}>
                  <td>{row.name}</td>
                  <td>{row.category}</td>
                  <td data-side="wgpu">
                    <RustState cell={row.wgpu} />
                  </td>
                  <td data-side="web">
                    <WebState cell={row.web} />
                  </td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </div>
    </main>
  );
}

export function App() {
  return (
    <div class="gallery">
      <Bar />
      <Show when={gallery.view === "coverage"} fallback={<GalleryPage />}>
        <CoveragePage />
      </Show>
    </div>
  );
}
