import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// Only the trial so far. Nobody of a team gets these files.
export default defineConfig({
  plugins: [react()],
  build: {
    outDir: "../target/web-trial",
    emptyOutDir: true,
    cssCodeSplit: false,
    modulePreload: { polyfill: false },
    target: "es2023",
    rollupOptions: {
      input: { parts: "trial/parts.tsx", page: "trial/page.tsx" },
      output: {
        entryFileNames: "[name].js",
        chunkFileNames: "shared-[name].js",
        assetFileNames: "trial[extname]",
      },
    },
  },
});
