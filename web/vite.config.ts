import react from "@vitejs/plugin-react";
import type { BuildEnvironmentOptions, Plugin } from "vite";
import { build } from "vite";
import { defineConfig } from "vitest/config";

import { inRem } from "./design/rem.ts";

const shared: BuildEnvironmentOptions = { emptyOutDir: true, modulePreload: { polyfill: false }, target: "es2023" };

const BESIDE_EDITOR = /\/(app\/moved|app\/folder\/shown|app\/page\/(aim|icon)|client\/which|design\/notes)\.tsx?$/;

/** What `cargo xtask app` puts into the program. A name changes with the content, so a browser may keep the file. */
const app: BuildEnvironmentOptions = {
  ...shared,
  outDir: "../target/web-app",
  assetsDir: "",
  assetsInlineLimit: 0,
  manifest: "manifest.json",
  rollupOptions: {
    input: "app/main.tsx",
    // What the editor shares with the page around it. Else Vite puts these into the files of the page and of the folder, and
    // then the editor needs all of both.
    // A server gives a script only if its name ends as that of a script.
    output: { assetFileNames: ({ names }) => (names[0]?.endsWith(".mjs") ? "[name]-[hash].js" : "[name]-[hash][extname]"), codeSplitting: { includeDependenciesRecursively: false, groups: [{ name: "beside-editor", test: BESIDE_EDITOR }] } },
  },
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

/** No built file may hold an address of a file, since that could tell on which computer it was built. The reader of PDFs has
 * one in the words of an error that no browser ever meets. */
const noFileAddress: Plugin = {
  name: "no-file-address",
  enforce: "pre",
  transform: (code, id) => (id.endsWith("/pdfjs-dist/build/pdf.min.mjs") ? { code: code.replace("only supports file:// URLs", "only supports URLs of files"), map: null } : undefined),
};

/** The script that the server puts into a trusted frame. It is one file, not a part of the app: a browser runs it without
 * a module tag. So it is built by itself, after the app, into the same folder. */
const frameClient = (): Plugin => {
  let root = "";
  let outDir = "";
  let done = false;
  return {
    name: "frame-client",
    apply: "build",
    configResolved(config) {
      root = config.root;
      outDir = config.build.outDir;
    },
    async closeBundle() {
      if (done) return;
      done = true;
      await build({
        configFile: false,
        root,
        logLevel: "warn",
        build: {
          outDir,
          emptyOutDir: false,
          target: "es2023",
          assetsDir: "",
          assetsInlineLimit: 0,
          rollupOptions: {
            input: { "frame-client": `${root}/client/frame-client.ts` },
            output: { format: "iife", entryFileNames: "frame-client-[hash].js" },
          },
        },
      });
    },
  };
};

export default defineConfig(({ mode }) => ({
  plugins: [react(), letters, ...(mode === "trial" || mode === "sample" ? [] : [frameClient()])],
  // The tour's pictures are copied flat beside the built app, outside the manifest: they load only with the tour, and
  // their fixed names never enter the first load. Only the app carries them; the trial and sample builds have no tour.
  publicDir: mode === "trial" || mode === "sample" ? false : "app/tour/pictures",
  // What draws a PDF is built as a program of its own.
  worker: { plugins: () => [noFileAddress] },
  // The server gives the files from a folder of its own, so a part that comes later finds its styles from its script.
  base: "./",
  build: { app, trial, sample }[mode] ?? app,
  // Otherwise a test reads every file of styles as empty.
  test: { css: true },
}));
