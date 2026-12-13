import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import Minimap from "./Minimap.svelte";
import type { MinimapTick } from "./overview-mapping";

const TICKS: readonly MinimapTick[] = [
  { firstPage: 1, lastPage: 1, lit: true, current: false, label: "Almacenamiento" },
  { firstPage: 2, lastPage: 3, lit: false, current: true },
  { firstPage: 4, lastPage: 5, lit: false, current: false, label: "Replicación" },
];
const SUMMARY = "You are on page 2.";

function renderMinimap() {
  const onSelectPage = vi.fn();
  render(Minimap, { ticks: TICKS, summary: SUMMARY, onSelectPage });
  return { onSelectPage };
}

describe("Minimap", () => {
  it("names each tick by its pages, translation state and chapter", () => {
    renderMinimap();

    expect(screen.getByRole("navigation", { name: m["reader.minimap.label"]() })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: `${m["reader.minimap.pageTranslated"]({ page: 1 })} Almacenamiento` })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: m["reader.minimap.rangePending"]({ first: 2, last: 3 }) })).toHaveAttribute("aria-current", "page");
    expect(screen.getByText(SUMMARY)).toBeInTheDocument();
  });

  it("goes to the first page of a tick when chosen", async () => {
    const user = userEvent.setup();
    const { onSelectPage } = renderMinimap();

    await user.click(screen.getByText("Replicación"));

    expect(onSelectPage).toHaveBeenCalledExactlyOnceWith(4);
  });

  it("is one tab stop on the current tick and moves between ticks with the arrows", async () => {
    const user = userEvent.setup();
    const { onSelectPage } = renderMinimap();

    await user.tab();
    expect(screen.getByRole("button", { name: m["reader.minimap.rangePending"]({ first: 2, last: 3 }) })).toHaveFocus();

    await user.keyboard("{ArrowDown}{Enter}");

    expect(onSelectPage).toHaveBeenCalledExactlyOnceWith(4);
  });
});
