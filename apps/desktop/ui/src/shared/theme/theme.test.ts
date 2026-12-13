import { THEME, THEME_PREFERENCE, resolveTheme } from "./theme";

describe("resolveTheme", () => {
  it("follows a dark system scheme by default", () => {
    expect(resolveTheme(THEME_PREFERENCE.SYSTEM, true)).toBe(THEME.DARK);
  });

  it("follows a light system scheme by default", () => {
    expect(resolveTheme(THEME_PREFERENCE.SYSTEM, false)).toBe(THEME.LIGHT);
  });

  it("keeps an explicit choice regardless of the system scheme", () => {
    expect(resolveTheme(THEME_PREFERENCE.SEPIA, true)).toBe(THEME.SEPIA);
  });
});
