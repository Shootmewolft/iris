import { paraglideVitePlugin } from "@inlang/paraglide-js";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vitest/config";

const DEV_SERVER_PORT = 1420;
const PARAGLIDE_STRATEGY = ["localStorage", "preferredLanguage", "baseLocale"] as const;

export default defineConfig({
  plugins: [
    paraglideVitePlugin({
      project: "./project.inlang",
      outdir: "./src/shared/i18n/paraglide",
      strategy: [...PARAGLIDE_STRATEGY],
      emitTsDeclarations: true,
    }),
    tailwindcss(),
    svelte(),
    svelteTesting(),
  ],
  clearScreen: false,
  server: {
    port: DEV_SERVER_PORT,
    strictPort: true,
  },
  build: {
    outDir: "dist",
    target: "es2022",
  },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test-setup.ts"],
    include: ["src/**/*.test.ts"],
  },
});
