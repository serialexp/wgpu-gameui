# Stories

One file per story, `<category>/<Name>.story.tsx`, beside the manifest's
category folders. A story exports the manifest ids it shows and a component
that shows them, in the states of the upstream `.card.html`:

```tsx
export const claims = ["keys/Key"];

export default function KeyStory() {
  return <Key>Save</Key>;
}
```

`claims` must be a literal array: `pnpm coverage` and the gates read it
without running the story (`scripts/stories-lib.ts`), and every id must be in
the manifest.

To look at a story without opening the gallery, run `pnpm shot
timeline/Timeline` in `web/`. It writes a PNG per component in Forge and in
Overlay to `test_output/web_gallery/` at the repo root.
