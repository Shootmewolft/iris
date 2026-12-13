import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://shootmewolft.github.io",
  base: "/iris",
  build: {
    inlineStylesheets: "never",
  },
});
