import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import UpdateCard from "./UpdateCard.svelte";

function renderCard(overrides: Record<string, unknown> = {}) {
  const callbacks = { onRestart: vi.fn(), onLater: vi.fn() };
  render(UpdateCard, { version: "0.4.0", notes: ["Exportación a EPUB", "Glosario global"], installing: false, failed: false, ...callbacks, ...overrides });
  return callbacks;
}

describe("UpdateCard", () => {
  it("announces the ready version with its release notes", () => {
    renderCard();

    const card = screen.getByRole("status");
    expect(card).toHaveTextContent(m["updates.card.title"]({ version: "0.4.0" }));
    expect(card).toHaveTextContent(m["updates.card.body"]());
    expect(screen.getByRole("list", { name: m["updates.card.notes"]() }).children).toHaveLength(2);
  });

  it("restarts now or postpones the update", async () => {
    const user = userEvent.setup();
    const { onRestart, onLater } = renderCard();

    await user.click(screen.getByRole("button", { name: m["updates.card.restart"]() }));
    await user.click(screen.getByRole("button", { name: m["updates.card.later"]() }));

    expect(onRestart).toHaveBeenCalledOnce();
    expect(onLater).toHaveBeenCalledOnce();
  });

  it("shows no notes list without notes", () => {
    renderCard({ notes: [] });

    expect(screen.queryByRole("list")).toBeNull();
  });

  it("disables restarting while installing", () => {
    renderCard({ installing: true });

    expect(screen.getByRole("button", { name: m["updates.card.restarting"]() })).toBeDisabled();
  });

  it("explains a failed installation", () => {
    renderCard({ failed: true });

    expect(screen.getByRole("alert")).toHaveTextContent(m["updates.card.failed"]());
  });
});
