import react from "@vitejs/plugin-react";
import type { BuildEnvironmentOptions } from "vite";
import { defineConfig } from "vitest/config";

const shared: BuildEnvironmentOptions = { emptyOutDir: true, modulePreload: { polyfill: false }, target: "es2023" };

/** What `cargo xtask app` puts into the program. A name changes with the content, so a browser may keep the file. */
const app: BuildEnvironmentOptions = {
  ...shared,
  outDir: "../target/web-app",
  assetsDir: "",
  assetsInlineLimit: 0,
  manifest: "manifest.json",
  rollupOptions: { input: "app/main.tsx" },
};

/** Only for tests. Nobody of a team gets these files. */
const trial: BuildEnvironmentOptions = {
  ...shared,
  outDir: "../target/web-trial",
  cssCodeSplit: false,
  rollupOptions: {
    input: { parts: "trial/parts.tsx", page: "trial/page.tsx" },
    output: {
      entryFileNames: "[name].js",
      chunkFileNames: "shared-[name].js",
      assetFileNames: "trial[extname]",
    },
  },
};

/** Each part of the look, to lay beside the pictures of the approved design. Only for builders. */
const sample: BuildEnvironmentOptions = {
  ...shared,
  outDir: "../target/web-sample",
  rollupOptions: { input: { sample: "sample/main.tsx" }, output: { entryFileNames: "[name].js", assetFileNames: "sample[extname]" } },
};

export default defineConfig(({ mode }) => ({
  plugins: [react()],
  build: { app, trial, sample }[mode] ?? app,
  // Otherwise a test reads every file of styles as empty.
  test: { css: true },
}));
