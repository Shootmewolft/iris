import { mount } from "svelte";
import AppShell from "./app/AppShell.svelte";
import { getLocale } from "./shared/i18n";
import "./app.css";

const APP_ROOT_ID = "app";

const target = document.getElementById(APP_ROOT_ID);

if (target) {
  document.documentElement.lang = getLocale();
  mount(AppShell, { target });
}
