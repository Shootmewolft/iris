import { DARK_SCHEME_QUERY, THEME_ATTRIBUTE, THEME_PREFERENCE, resolveTheme, type Theme, type ThemePreference } from "./theme";

const MEDIA_CHANGE_EVENT = "change";

class ThemeState {
  preference = $state<ThemePreference>(THEME_PREFERENCE.SYSTEM);
  systemPrefersDark = $state(false);
  readonly current: Theme = $derived(resolveTheme(this.preference, this.systemPrefersDark));

  setPreference(preference: ThemePreference): void {
    this.preference = preference;
  }

  watchSystemScheme(): () => void {
    const query = window.matchMedia(DARK_SCHEME_QUERY);
    const sync = () => {
      this.systemPrefersDark = query.matches;
    };
    sync();
    query.addEventListener(MEDIA_CHANGE_EVENT, sync);
    return () => query.removeEventListener(MEDIA_CHANGE_EVENT, sync);
  }

  applyTo(root: HTMLElement): void {
    root.setAttribute(THEME_ATTRIBUTE, this.current);
  }
}

export const themeState = new ThemeState();
