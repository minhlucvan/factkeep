import react from "@vitejs/plugin-react";
import { defineConfig, type BuildEnvironmentOptions } from "vite";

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

export default defineConfig(({ mode }) => ({ plugins: [react()], build: mode === "trial" ? trial : app }));
