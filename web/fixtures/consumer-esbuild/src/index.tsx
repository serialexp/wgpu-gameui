// The smoke page: package components on Forge's fonts, icons, cursors and
// themes. fixtures/consumers.test.ts drives it through `window.forgeFixture`.
// Kept identical in both fixtures apart from how the CSS arrives; it can't be
// shared, since a file outside the fixture would resolve its own solid-js.
import { createSignal } from "solid-js";
import { render } from "solid-js/web";
import { ForgePortal, setDensity, ThemeRoot } from "@aeolun/forge-solid";
import { forgeCss } from "@aeolun/forge-solid/css";
// Text-CSS consumers inject the package's CSS themselves; its fonts load
// from where esbuild.config.mjs copied the package's assets/.
const style = document.createElement("style");
style.textContent = forgeCss(new URL("forge-assets/", import.meta.url).href);
document.head.append(style);
// An app-owned signal drives a package component: it only updates if the app
// and the package share one solid-js.
const [slug, setSlug] = createSignal("forge");
(window as unknown as { forgeFixture: unknown }).forgeFixture = { setSlug, setDensity };

render(
  () => (
    <ThemeRoot theme={slug()} id="root">
      <p id="mono" style={{ "font-family": "var(--font-mono)", "font-weight": 600 }}>
        Forge 600
      </p>
      <i id="icon" class="ph-fill ph-play" />
      <div id="cursor" style={{ cursor: "var(--cursor-grab)" }}>
        grab me
      </div>
      <ForgePortal>
        <div id="popup">popup</div>
      </ForgePortal>
    </ThemeRoot>
  ),
  document.getElementById("app") as HTMLElement,
);
