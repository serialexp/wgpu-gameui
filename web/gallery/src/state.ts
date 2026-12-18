// The gallery's store: which view shows, the stories, and the Rust gallery's
// report for the coverage page. Theme and density live in the package's own
// store (themes.ts).
import { createStore } from "solid-js/store";
import type { RustReport } from "../../scripts/coverage-model.ts";
import { type GalleryStory, registeredStories } from "./stories.ts";

export type View = "gallery" | "coverage";

/** The Rust report as `pnpm coverage` copies it to public/rust/report.json. */
export type RustLoad =
  | { state: "loading" }
  | { state: "loaded"; report: RustReport; modified: string }
  | { state: "absent"; reason: string };

const [gallery, setGallery] = createStore({
  view: "gallery" as View,
  stories: registeredStories as GalleryStory[],
  rust: { state: "loading" } as RustLoad,
});

export { gallery };

export function showView(view: View) {
  setGallery("view", view);
}

/** Replace the stories (tests). */
export function setGalleryStories(stories: GalleryStory[]) {
  setGallery("stories", stories);
}

export function setRust(load: RustLoad) {
  setGallery("rust", load);
}

/** Fetch the Rust report `pnpm coverage` left in public/rust/. */
export async function loadRustReport(url = "rust/report.json") {
  try {
    const response = await fetch(url);
    if (!response.ok) {
      setRust({ state: "absent", reason: "run `pnpm coverage` to bring in the Rust gallery's report" });
      return;
    }
    const { report, modified } = (await response.json()) as { report: RustReport; modified: string };
    setRust({ state: "loaded", report, modified });
  } catch (error) {
    setRust({ state: "absent", reason: `the report could not be read: ${String(error)}` });
  }
}
