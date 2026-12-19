// Node-side browser commands for the perf project: a V8 CPU profile of one benchmark over CDP,
// for `BENCH_PROFILE=<regex> pnpm bench` (bench/README.md). The test page runs in an iframe of
// the same origin, so it shares the page's renderer and its profiler.

import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import type { CDPSession } from "playwright";
import type { BrowserCommand } from "vitest/node";
import { type CpuProfile, type DecodedMap, inlineMap, remap, report, summarise } from "../scripts/cpuprofile.ts";

const sessions = new Map<string, CDPSession>();

export const profileStart: BrowserCommand<[]> = async (ctx) => {
  if (!("page" in ctx)) throw new Error("profiling needs the playwright provider");
  const cdp = await ctx.context.newCDPSession(ctx.page);
  await cdp.send("Profiler.enable");
  await cdp.send("Profiler.setSamplingInterval", { interval: 100 });
  await cdp.send("Profiler.start");
  sessions.set(ctx.sessionId, cdp);
};

/** Stop the profile, write it to `path` (relative to web/) and return the busiest functions. */
export const profileStop: BrowserCommand<[path: string]> = async (ctx, path) => {
  const cdp = sessions.get(ctx.sessionId);
  if (!cdp) throw new Error("profileStop without profileStart");
  sessions.delete(ctx.sessionId);
  const { profile } = await cdp.send("Profiler.stop");
  await cdp.detach();
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, JSON.stringify(profile));
  return report(summarise(remap(profile, await servedMaps(profile))));
};

/** The inline source maps of the modules the profile ran, fetched back from the Vite server. */
async function servedMaps(p: CpuProfile): Promise<Map<string, DecodedMap>> {
  const urls = new Set(p.nodes.map((n) => n.callFrame.url).filter((u) => /^https?:\/\//.test(u)));
  const maps = new Map<string, DecodedMap>();
  await Promise.all(
    [...urls].map(async (url) => {
      const res = await fetch(url);
      const m = res.ok ? inlineMap(await res.text()) : null;
      if (m) maps.set(url, m);
    }),
  );
  return maps;
}
