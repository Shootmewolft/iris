import { describe, expect, it } from "vitest";
import { UI_LANGUAGE_SYSTEM } from "../features/settings";
import { LOCALE_ACTION, localeAction } from "./ui-language";

describe("localeAction", () => {
  it("keeps an explicit language that is already active", () => {
    expect(localeAction("es", "es", "en")).toEqual({ kind: LOCALE_ACTION.KEEP });
  });

  it("sets an explicit language that differs from the active one", () => {
    expect(localeAction("en", "es", "es")).toEqual({ kind: LOCALE_ACTION.SET, locale: "en" });
  });

  it("keeps the system language when it is already active", () => {
    expect(localeAction(UI_LANGUAGE_SYSTEM, "es", "es")).toEqual({ kind: LOCALE_ACTION.KEEP });
  });

  it("switches to the system language when another one is active", () => {
    expect(localeAction(UI_LANGUAGE_SYSTEM, "en", "es")).toEqual({ kind: LOCALE_ACTION.SET, locale: "es" });
  });
});
