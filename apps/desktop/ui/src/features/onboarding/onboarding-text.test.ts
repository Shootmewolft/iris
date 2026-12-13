import { autonym, capitalize, displayPath, splitAroundPlaceholder } from "./onboarding-text";

describe("splitAroundPlaceholder", () => {
  it("returns the text before and after the placeholder", () => {
    expect(splitAroundPlaceholder("Ya tienes modelos? \u0000 y no descargues nada.", "\u0000")).toEqual({
      before: "Ya tienes modelos? ",
      after: " y no descargues nada.",
    });
  });

  it("keeps the whole text before when the placeholder is missing", () => {
    expect(splitAroundPlaceholder("Sin enlace", "\u0000")).toEqual({ before: "Sin enlace", after: "" });
  });
});

describe("capitalize", () => {
  it("uppercases the first letter for the given locale", () => {
    expect(capitalize("español", "es")).toBe("Español");
    expect(capitalize("", "es")).toBe("");
  });
});

describe("autonym", () => {
  it("names each language in itself", () => {
    expect(autonym("en")).toBe("English");
    expect(autonym("es")).toBe("Español");
  });
});

describe("displayPath", () => {
  it("shortens paths inside the home folder with a tilde", () => {
    expect(displayPath("/home/reader/.local/share/iris/library.db", "/home/reader")).toBe("~/.local/share/iris/library.db");
  });

  it("leaves other paths and unknown homes untouched", () => {
    expect(displayPath("/srv/iris/library.db", "/home/reader")).toBe("/srv/iris/library.db");
    expect(displayPath("/home/readers/library.db", "/home/reader")).toBe("/home/readers/library.db");
    expect(displayPath("/home/reader/library.db", null)).toBe("/home/reader/library.db");
  });
});
