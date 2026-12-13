import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { m } from "../../i18n";
import AppHeader from "./AppHeader.svelte";

const LINKS = [
  { id: "glossary", label: "Glossaries" },
  { id: "models", label: "Models" },
  { id: "settings", label: "Settings" },
] as const;

function renderHeader(overrides: { current?: string; onInput?: (value: string) => void } = {}) {
  const onNavigate = vi.fn();
  const onHome = vi.fn();
  const onInput = overrides.onInput ?? vi.fn();
  render(AppHeader, {
    links: LINKS,
    current: overrides.current,
    search: { label: "Search", placeholder: "Search books", value: "", onInput },
    onHome,
    onNavigate,
  });
  return { onNavigate, onHome, onInput };
}

describe("AppHeader", () => {
  it("marks the current section and navigates to another", async () => {
    const { onNavigate } = renderHeader({ current: "models" });
    expect(screen.getByRole("button", { name: "Models" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("button", { name: "Settings" })).not.toHaveAttribute("aria-current");
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    expect(onNavigate).toHaveBeenCalledWith("settings");
  });

  it("goes home from the brand", async () => {
    const { onHome } = renderHeader();
    await userEvent.click(screen.getByRole("button", { name: m["app.header.home"]() }));
    expect(onHome).toHaveBeenCalledOnce();
  });

  it("focuses the search with Ctrl K and reports typed text", async () => {
    const onInput = vi.fn();
    renderHeader({ onInput });
    await userEvent.keyboard("{Control>}k{/Control}");
    const search = screen.getByRole("searchbox", { name: "Search" });
    expect(search).toHaveFocus();
    await userEvent.type(search, "a");
    expect(onInput).toHaveBeenCalledWith("a");
  });
});
