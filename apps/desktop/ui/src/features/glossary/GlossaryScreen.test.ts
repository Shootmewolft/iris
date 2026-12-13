import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import type { DocumentGlossaryDto } from "../../shared/ipc";
import { commands } from "../../shared/ipc";
import { m } from "../../shared/i18n";
import GlossaryScreen from "./GlossaryScreen.svelte";

vi.mock("../../shared/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../shared/ipc")>();
  return {
    ...actual,
    commands: {
      glossaryList: vi.fn(),
      glossarySaveTerm: vi.fn(),
      glossaryDeleteTerm: vi.fn(),
      glossaryListGlobal: vi.fn(),
      glossarySaveGlobalTerm: vi.fn(),
      glossaryDeleteGlobalTerm: vi.fn(),
      libraryList: vi.fn(),
    },
  };
});

const TITLE = "Foundations of Data Systems";
const DOCUMENT_ID = "1";
const GLOSSARY: DocumentGlossaryDto = {
  sourceLang: "en",
  targetLang: "es",
  entries: [
    { source: "log", rendering: { kind: "translate", text: "registro" }, scope: "document", paragraphs: 112, overridden: false },
    { source: "throughput", rendering: { kind: "translate", text: "rendimiento" }, scope: "document", paragraphs: 21, overridden: false },
    { source: "overfitting", rendering: { kind: "translate", text: "sobreajuste" }, scope: "global", paragraphs: 3, overridden: false },
  ],
};
const GLOBAL_GLOSSARY: DocumentGlossaryDto = {
  sourceLang: "en",
  targetLang: "es",
  entries: [{ source: "overfitting", rendering: { kind: "translate", text: "sobreajuste" }, scope: "global", paragraphs: 3, overridden: false }],
};

function table() {
  return screen.getByRole("table", { name: m["glossary.table.label"]() });
}

describe("GlossaryScreen", () => {
  beforeEach(() => {
    vi.mocked(commands.glossaryList).mockResolvedValue(GLOSSARY);
    vi.mocked(commands.glossaryListGlobal).mockResolvedValue(GLOBAL_GLOSSARY);
    vi.mocked(commands.glossarySaveTerm).mockResolvedValue({ requeued: 21 });
  });

  afterEach(() => vi.clearAllMocks());

  it("opens on the book tab and switches to the global glossary", async () => {
    const user = userEvent.setup();
    render(GlossaryScreen, { documentId: DOCUMENT_ID, documentTitle: TITLE, query: "" });
    await screen.findByText("registro");

    const tabs = screen.getAllByRole("tab");
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual([m["glossary.tabGlobalOne"](), TITLE]);
    expect(screen.getByRole("tab", { name: TITLE })).toHaveAttribute("aria-selected", "true");
    expect(within(table()).queryByText("sobreajuste")).not.toBeInTheDocument();

    await user.click(screen.getByRole("tab", { name: m["glossary.tabGlobalOne"]() }));

    expect(within(table()).queryByText("registro")).not.toBeInTheDocument();
    expect(within(table()).getByText("sobreajuste")).toBeInTheDocument();
    expect(commands.glossaryList).toHaveBeenCalledWith(1);
  });

  it("renders no back button or header of its own", async () => {
    render(GlossaryScreen, { documentId: DOCUMENT_ID, documentTitle: TITLE, query: "" });
    await screen.findByText("registro");

    expect(screen.getByRole("heading", { level: 1, name: m["glossary.title"]() })).toBeInTheDocument();
    expect(screen.queryByRole("banner")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /volver|back/i })).not.toBeInTheDocument();
  });

  it("filters the terms by the search text", async () => {
    render(GlossaryScreen, { documentId: DOCUMENT_ID, documentTitle: TITLE, query: "RENDI" });
    await screen.findByText("rendimiento");

    expect(within(table()).queryByText("registro")).not.toBeInTheDocument();
  });

  it("names the book tab after the book when no title is passed in", async () => {
    vi.mocked(commands.libraryList).mockResolvedValue([
      { id: 1, title: TITLE, fileName: "ddia.pdf", sectionCount: 590, lastSection: 41, sourceLang: "en", targetLang: "es", openedAt: 0, hasPages: true },
    ]);
    render(GlossaryScreen, { documentId: DOCUMENT_ID, query: "" });

    expect(await screen.findByRole("tab", { name: TITLE })).toHaveAttribute("aria-selected", "true");
    expect(screen.getAllByRole("tab").every((tab) => tab.textContent?.trim() !== "")).toBe(true);
  });

  it("shows only the global glossary when no book is open", async () => {
    render(GlossaryScreen, { documentId: null, query: "" });
    await screen.findByText("sobreajuste");

    expect(commands.glossaryListGlobal).toHaveBeenCalled();
    expect(commands.glossaryList).not.toHaveBeenCalled();
    expect(screen.getAllByRole("tab").map((tab) => tab.textContent?.trim())).toEqual([m["glossary.tabGlobalOne"]()]);
    expect(screen.getAllByRole("option").map((option) => option.textContent)).toEqual([m["glossary.form.scopeGlobal"]()]);
  });

  it("edits a term and says in its row how many paragraphs are being retranslated", async () => {
    const user = userEvent.setup();
    render(GlossaryScreen, { documentId: DOCUMENT_ID, documentTitle: TITLE, query: "" });
    await screen.findByText("registro");

    await user.click(screen.getByRole("button", { name: m["glossary.table.edit"]({ term: "log" }) }));
    const translation = screen.getByLabelText(m["glossary.form.translation"]());
    await user.clear(translation);
    await user.type(translation, "bitácora");
    await user.click(screen.getByRole("button", { name: m["glossary.form.update"]() }));

    expect(commands.glossarySaveTerm).toHaveBeenCalledWith(1, {
      scope: "document",
      source: "log",
      rendering: { kind: "translate", text: "bitácora" },
      replacing: { scope: "document", source: "log" },
    });
    const row = (await within(table()).findByText("log")).closest("tr") as HTMLElement;
    expect(within(row).getByText(m["glossary.change.requeued"]({ count: 21 }))).toBeInTheDocument();
  });
});
