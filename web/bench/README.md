# Browser benchmarks

The components at the sizes real data reaches, in headless Chromium, against the **production**
build of Solid. They measure; they never gate a commit. `pnpm test` doesn't run them, and nothing
asserts a duration (correctness tests count what matters instead: rows mounted, reads per append,
nodes disposed). Design and the recorded numbers: `docs/design/forge-web.md`, "Performance".

```sh
pnpm bench                       # run them all and print the tables
pnpm bench lists                 # one file (any vitest filter: file name, -t "<test name>")
pnpm bench:compare               # run them all, then report each against bench/baseline.json
pnpm bench:compare dialogs       # the same for a subset
pnpm bench:compare --no-run      # compare the last run (bench/.latest/) without running again
pnpm bench:record                # run them all and rewrite bench/baseline.json
BENCH_PROFILE='timeline\.rig' pnpm bench editors   # CPU-profile the benches whose names match
```

`bench:compare` flags a median that moved by more than 20 % *and* 0.5 ms (the timer's resolution
is 0.1 ms) and every median over the 16.7 ms budget. Both commands warn when the 1-minute load
average is above half the cores: the machine is shared, other agents' builds inflate every number,
and a baseline recorded under load is a bad baseline. The baseline also carries the host name, CPU,
Chromium version, commit and load average it was recorded with; comparing on another machine warns.

## What a number means

Each bench reports milliseconds of **main-thread time** for one operation and the frame it causes:
the action itself and its microtasks, the style and layout it forces, then the next frame from its
first `requestAnimationFrame` callback until it has painted (the components' own rAF callbacks,
style, layout, `ResizeObserver` callbacks, paint). It does not count the wait for that frame:
headless Chromium keeps its 60 Hz clock whatever flags it is given, so wall time to the next frame
is mostly vsync. Raster and compositing on other threads aren't counted either. See `frameCost` in
`harness.tsx`.

Names say what was measured: `<component>.<size>.<operation>.<kind>`, where the kind is

- `.frame`: one action and the frame it causes (`frameCost`), the usual case;
- `.held`: one frame of something animating on its own with no action, such as a held drag
  auto-scrolling (`heldFrameCost`).

Each bench runs two warm-up samples and then 20 (fewer for slow mounts). The table and the
baseline keep the median, p75 and minimum; the median is the number to read, since a shared machine
throws the occasional long sample.

The data is the same the browser tests use (`packages/forge-solid/src/scale.test-util.ts`), so a
bench and the test that counts the same behaviour look at the same rows.

## Profiling

`BENCH_PROFILE=<regex>` records a V8 CPU profile over each matching bench's whole run (setup and
warm-up included) through the Chrome DevTools Protocol (`commands.ts`), writes it to
`bench/.latest/<name>.cpuprofile` (open it in Chrome DevTools' Performance panel) and prints the
busiest functions by self and total time, mapped back to source lines through the modules' source
maps. A function's self time includes a layout it forces: `getBoundingClientRect` or `clientWidth`
high in the list means a forced layout, not slow JavaScript.

## Adding a bench

Put it in the `*.bench.tsx` file for its group (one file per area, not per component), take its
data from `scale.test-util.ts`, and measure with `measure(bench, name, action, opts)` from
`harness.tsx`. An operation that toggles (select, filter, scroll) alternates between two states so
every sample does the same work; state a sample needs restored goes in `beforeEach`, which is
outside the measurement. Then record a new baseline.
