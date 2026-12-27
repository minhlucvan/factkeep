import react from "@vitejs/plugin-react";
import type { BuildEnvironmentOptions, Plugin } from "vite";
import { defineConfig } from "vitest/config";

import { inRem } from "./design/rem.ts";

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

/** The style of the design stays as it is in its file. Only what a browser gets has the letters in rem. */
const letters: Plugin = {
  name: "letters-in-rem",
  enforce: "pre",
  transform: (code, id) => (id.endsWith("/design/app.css") ? { code: inRem(code), map: null } : undefined),
};

export default defineConfig(({ mode }) => ({
  // Each part finds the others beside itself, wherever the server has them. Else the styles of a later part are missed.
  base: "./",
  plugins: [react(), letters],
  build: { app, trial, sample }[mode] ?? app,
  // Otherwise a test reads every file of styles as empty.
  test: { css: true },
}));
