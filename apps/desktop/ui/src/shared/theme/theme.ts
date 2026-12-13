export const THEME = {
  LIGHT: "light",
  SEPIA: "sepia",
  DARK: "dark",
} as const;

export type Theme = (typeof THEME)[keyof typeof THEME];

export const THEME_PREFERENCE = {
  SYSTEM: "system",
  ...THEME,
} as const;

export type ThemePreference = (typeof THEME_PREFERENCE)[keyof typeof THEME_PREFERENCE];

export const THEME_ATTRIBUTE = "data-theme";
export const DARK_SCHEME_QUERY = "(prefers-color-scheme: dark)";

export function resolveTheme(preference: ThemePreference, systemPrefersDark: boolean): Theme {
  if (preference !== THEME_PREFERENCE.SYSTEM) {
    return preference;
  }
  return systemPrefersDark ? THEME.DARK : THEME.LIGHT;
}
