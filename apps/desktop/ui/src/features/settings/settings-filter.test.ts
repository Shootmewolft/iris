import { matchesQuery } from "./settings-filter";

describe("matchesQuery", () => {
  it("matches everything when the query is blank", () => {
    expect(matchesQuery("   ", "Hilos")).toBe(true);
  });

  it("ignores case and accents in both the query and the text", () => {
    expect(matchesQuery("TRADUCCION", "Traducción")).toBe(true);
    expect(matchesQuery("cache", "Caché de imágenes")).toBe(true);
  });

  it("matches when any of the texts contains the query", () => {
    expect(matchesQuery("dpi", "OCR", "Motor y resolución en DPI")).toBe(true);
    expect(matchesQuery("vram", "Idioma", "Menús y botones")).toBe(false);
  });
});
