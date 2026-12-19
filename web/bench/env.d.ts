declare global {
  /** Set by the perf project from BENCH_PROFILE (vitest.config.ts): a regex of bench names to CPU-profile. */
  const __BENCH_PROFILE__: string;
}

declare module "vitest/browser" {
  interface BrowserCommands {
    profileStart: () => Promise<void>;
    profileStop: (path: string) => Promise<string>;
  }
}

export {};
