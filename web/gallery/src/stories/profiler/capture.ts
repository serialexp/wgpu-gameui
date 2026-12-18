// A synthetic Tracy-style capture (upstream's profiler card): `n` frames of a game loop, render
// thread, three job workers and a GPU queue, with hitches at frames 57, 163 and 201.
import type { ProfThread, ProfZone } from "@aeolun/forge-solid";

export interface Capture {
  frames: { start: number; end: number }[];
  durs: number[];
  threads: ProfThread[];
}

export const BUDGET = 1000 / 60;
export const FIRST = 18240;

type Part = [string, number, ((a: number, d: number) => void)?];

export function capture(n = 240, seed = 7): Capture {
  let s0 = seed;
  const rnd = () => {
    s0 = (s0 * 16807) % 2147483647;
    return s0 / 2147483647;
  };
  const frames: { start: number; end: number }[] = [];
  const T: Record<string, ProfZone[]> = { main: [], render: [], w0: [], w1: [], w2: [], gpu: [] };
  const Z = (k: string, name: string, s: number, e: number, depth: number, src: string, wait?: boolean) => {
    T[k].push({ name, start: s, end: e, depth, src, wait });
    return e;
  };
  const seq = (k: string, s: number, total: number, depth: number, parts: Part[], src: string) => {
    let c = s;
    const sum = parts.reduce((a, p) => a + p[1], 0);
    for (const [nm, wt, kids] of parts) {
      const d = ((total * wt) / sum) * 0.96;
      Z(k, nm, c, c + d, depth, `${src}:${40 + nm.length * 7}`);
      if (kids) kids(c + 0.01, d - 0.02);
      c += (total * wt) / sum;
    }
  };
  const jobs = ["Job: skin palette", "Job: frustum cull", "Job: particle sim", "Job: decode texture", "Job: navmesh query", "Job: audio mix"];
  let t = 0;
  for (let i = 0; i < n; i++) {
    const hitch = i === 57 ? 13 : i === 163 ? 21 : i === 201 ? 8 : 0;
    const work = 10.6 + rnd() * 2.4 + Math.sin(i / 11) * 0.8 + (rnd() < 0.07 ? 3.5 + rnd() * 2.5 : 0) + hitch;
    const ft = work + 1.1 + rnd() * 0.5;
    const s = t;
    const e = t + ft;
    frames.push({ start: s, end: e });
    let c = s + 0.04;
    Z("main", "GameLoop::tick", c, e - 0.06, 0, "engine/loop.rs:88");
    c = Z("main", "Input::poll", c + 0.02, c + 0.16 + rnd() * 0.06, 1, "engine/input.rs:31") + 0.03;
    const up = (work - hitch) * 0.46;
    Z("main", "World::update", c, c + up, 1, "engine/world.rs:120");
    seq(
      "main",
      c + 0.02,
      up - 0.04,
      2,
      [
        [
          "Physics::step",
          38,
          (a, d) =>
            seq(
              "main",
              a,
              d,
              3,
              [
                ["Broadphase", 22],
                ["Narrowphase", 36],
                ["Solver::iterate", 42],
              ],
              "physics/step.rs",
            ),
        ],
        [
          "AI::think",
          17,
          (a, d) => {
            for (let j = 0; j < 6; j++) Z("main", "Agent::plan", a + (d * j) / 6, a + (d * (j + 0.8)) / 6, 3, "game/ai/agent.rs:64");
          },
        ],
        ["Animation::sample", 15],
        [
          "Scripts::update (Lua)",
          26,
          (a, d) => {
            for (let j = 0; j < 48; j++)
              Z("main", "lua: on_update", a + (d * j) / 48, a + (d * (j + 0.55 + rnd() * 0.3)) / 48, 3, "scripts/actors/*.lua");
          },
        ],
      ],
      "engine/world.rs",
    );
    c += up + 0.04;
    const rp = (work - hitch) * 0.3 + hitch;
    Z("main", "Render::prepare", c, c + rp, 1, "render/frame.rs:212");
    const parts: Part[] = [
      ["Cull", 25],
      ["Sort draws", 10],
    ];
    if (hitch)
      parts.push([
        "Pipeline::compile",
        (hitch / rp) * 100 * 0.9,
        (a, d) =>
          seq(
            "main",
            a,
            d,
            3,
            [
              ["naga::validate", 30],
              ["wgpu::create_render_pipeline", 70],
            ],
            "render/pipeline_cache.rs",
          ),
      ]);
    parts.push(["Build cmd buffers", 50]);
    seq("main", c + 0.02, rp - 0.04, 2, parts, "render/frame.rs");
    c += rp + 0.04;
    Z("main", "Present (vsync wait)", c, e - 0.1, 1, "render/surface.rs:77", true);
    const rs = s + 0.25;
    const rw = 4.4 + rnd() * 1.6 + hitch * 0.15;
    Z("render", "Render::submit", rs, rs + rw, 0, "render/submit.rs:40");
    seq(
      "render",
      rs + 0.03,
      rw - 0.06,
      1,
      [
        ["Encode: shadows", 22],
        ["Encode: gbuffer", 30],
        ["Encode: lighting", 20],
        ["Encode: post", 16],
        ["Encode: UI", 12],
      ],
      "render/passes.rs",
    );
    Z("render", "Idle", rs + rw + 0.05, e + 0.2, 0, "render/submit.rs:18", true);
    ["w0", "w1", "w2"].forEach((k, wi) => {
      let jc = s + 0.6 + rnd() * 0.8;
      while (jc < s + work * 0.75) {
        const d = 0.25 + rnd() * 1.9;
        const nm = jobs[Math.floor(rnd() * jobs.length)];
        Z(k, nm, jc, jc + d, 0, `engine/jobs.rs:${90 + wi}`);
        if (d > 1.2) Z(k, "Fence wait", jc + d * 0.7, jc + d * 0.95, 1, "engine/jobs.rs:140", true);
        jc += d + 0.08 + rnd() * 1.4;
      }
    });
    const gs = s + 2.4;
    const gw = Math.min(ft - 3, 7.2 + rnd() * 2.6 + (i % 40 > 30 ? 2.2 : 0));
    Z("gpu", "GPU frame", gs, gs + gw, 0, "queue 0");
    seq(
      "gpu",
      gs + 0.05,
      gw - 0.1,
      1,
      [
        ["Shadow maps", 18],
        ["GBuffer", 26],
        ["SSAO", 9],
        ["Deferred lighting", 22],
        ["Bloom", 8],
        ["Tonemap + UI", 9],
      ],
      "render/passes.wgsl",
    );
    t = e;
  }
  const threads: ProfThread[] = [
    { id: "main", name: "Main", note: "tid 4412", zones: T.main },
    { id: "render", name: "Render", zones: T.render },
    { id: "w0", name: "Worker 0", zones: T.w0 },
    { id: "w1", name: "Worker 1", zones: T.w1 },
    { id: "w2", name: "Worker 2", zones: T.w2 },
    { id: "gpu", name: "GPU · queue 0", note: "calibrated", zones: T.gpu },
  ];
  return { frames, durs: frames.map((f) => f.end - f.start), threads };
}

/** Fractional frame index of time t. */
export function framePos(frames: { start: number; end: number }[], t: number): number {
  let lo = 0;
  let hi = frames.length - 1;
  while (lo < hi) {
    const m = (lo + hi + 1) >> 1;
    if (frames[m].start <= t) lo = m;
    else hi = m - 1;
  }
  const f = frames[lo];
  return lo + Math.max(0, Math.min(1, (t - f.start) / (f.end - f.start)));
}
