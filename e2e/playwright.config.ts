import { defineConfig } from "@playwright/test";

const port = Number(process.env.BLUTH_E2E_PORT ?? "9123");
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: ".",
  testMatch: "*.spec.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 20_000,
  expect: {
    timeout: 5_000,
  },
  reporter: "list",
  use: {
    baseURL,
    viewport: { width: 1280, height: 900 },
    reducedMotion: "reduce",
  },
  webServer: {
    command: `BLUTH_DOCS_ADDR=127.0.0.1:${port} cargo run --package bluth_docs`,
    url: `${baseURL}/examples`,
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
