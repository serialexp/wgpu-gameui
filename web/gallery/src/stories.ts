// The gallery's stories: every `stories/**/*.story.tsx`, each claiming the
// manifest ids it shows (see stories/README.md).
import type { Component } from "solid-js";

export interface GalleryStory {
  /** Relative to stories/, as `pnpm coverage` names it. */
  path: string;
  claims: readonly string[];
  Story: Component;
}

const modules = import.meta.glob<{ claims: readonly string[]; default: Component }>("./stories/**/*.story.tsx", {
  eager: true,
});

export const registeredStories: GalleryStory[] = Object.entries(modules)
  .map(([path, module]) => ({ path: path.slice("./stories/".length), claims: module.claims, Story: module.default }))
  .sort((a, b) => a.path.localeCompare(b.path));
