import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import type { SectionOverviewDto } from "../../shared/ipc";
import ExportDialog from "./ExportDialog.svelte";
import { EXPORT_LAYOUT, EXPORT_TARGET, MISSING_POLICY, exportTargets } from "./export-options";
import { EXPORT_PHASE } from "./export.svelte";

const TITLE = "Foundations of Data Systems";
const CHAPTER = { number: 3, firstSection: 1, lastSection: 2 };
const UNKNOWN = { kind: "unknown" } as const;
const TRANSLATED = { kind: "known", translated: 2, translatable: 2 } as const;

function sections(progress: SectionOverviewDto["progress"][]): SectionOverviewDto[] {
  return progress.map((value, index) => ({ section: index, headings: [], progress: value }));
}

function renderDialog(overrides: Record<string, unknown> = {}) {
  const callbacks = { onExport: vi.fn(), onRetry: vi.fn(), onClose: vi.fn() };
  render(ExportDialog, {
    targets: exportTargets("ddia.pdf"),
    phase: EXPORT_PHASE.CHOOSING,
    title: TITLE,
    sections: sections([TRANSLATED, TRANSLATED, TRANSLATED, TRANSLATED]),
    ...callbacks,
    ...overrides,
  });
  return callbacks;
}

function submitButton(format: string = m["export.format.epub.title"]()) {
  return screen.getByRole("button", { name: m["export.submit"]({ format }) });
}

describe("ExportDialog", () => {
  it("names the book under the title", () => {
    renderDialog();
    expect(screen.getByRole("dialog", { name: m["export.title"]() })).toHaveAccessibleDescription(TITLE);
  });

  it("exports the chosen format and layout of the whole book with notes", async () => {
    const { onExport } = renderDialog();
    await userEvent.click(screen.getByRole("radio", { name: new RegExp(m["export.format.markdown.title"]()) }));
    await userEvent.click(screen.getByRole("radio", { name: m["export.layout.bilingual"]() }));
    await userEvent.click(submitButton(m["export.format.markdown.title"]()));
    expect(onExport).toHaveBeenCalledWith({
      target: EXPORT_TARGET.MARKDOWN,
      layout: EXPORT_LAYOUT.BILINGUAL,
      range: { kind: "wholeBook" },
      includeNotes: true,
      missing: MISSING_POLICY.TRANSLATE_FIRST,
    });
  });

  it("names the primary action after the chosen format", async () => {
    renderDialog();
    await userEvent.click(screen.getByRole("radio", { name: new RegExp(m["export.format.pdf.title"]()) }));
    expect(submitButton(m["export.format.pdf.title"]())).toBeInTheDocument();
  });

  it("exports only the current chapter without notes", async () => {
    const { onExport } = renderDialog({ chapter: CHAPTER });
    await userEvent.selectOptions(screen.getByRole("combobox", { name: m["export.range.label"]() }), m["export.range.chapter"]({ number: 3 }));
    await userEvent.click(screen.getByRole("checkbox", { name: m["export.include.notes"]() }));
    await userEvent.click(submitButton());
    expect(onExport).toHaveBeenCalledWith(expect.objectContaining({ range: { kind: "sections", first: 1, last: 2 }, includeNotes: false }));
  });

  it("offers the chapter only when the reader is inside one", () => {
    renderDialog();
    expect(screen.queryByRole("option", { name: m["export.range.chapter"]({ number: 3 }) })).toBeNull();
  });

  it("exports a range of pages and blocks pages outside the book", async () => {
    const { onExport } = renderDialog();
    await userEvent.selectOptions(screen.getByRole("combobox", { name: m["export.range.label"]() }), m["export.range.pages"]());
    const first = screen.getByRole("spinbutton", { name: m["export.range.firstPage"]() });
    const last = screen.getByRole("spinbutton", { name: m["export.range.lastPage"]() });
    await userEvent.clear(last);
    await userEvent.type(last, "9");
    expect(screen.getByText(m["export.range.invalid"]({ total: 4 }))).toBeInTheDocument();
    expect(submitButton()).toBeDisabled();
    await userEvent.clear(first);
    await userEvent.type(first, "2");
    await userEvent.clear(last);
    await userEvent.type(last, "3");
    await userEvent.click(submitButton());
    expect(onExport).toHaveBeenCalledWith(expect.objectContaining({ range: { kind: "sections", first: 1, last: 2 } }));
  });

  it("warns about untranslated pages and passes the chosen way to handle them", async () => {
    const { onExport } = renderDialog({ sections: sections([TRANSLATED, UNKNOWN, UNKNOWN]) });
    expect(screen.getByText(m["export.missing.title"]({ count: 2 }))).toBeInTheDocument();
    await userEvent.click(screen.getByRole("radio", { name: m["export.missing.omit"]() }));
    await userEvent.click(submitButton());
    expect(onExport).toHaveBeenCalledWith(expect.objectContaining({ missing: MISSING_POLICY.OMIT }));
  });

  it("does not warn when the chosen pages are all translated", () => {
    renderDialog();
    expect(screen.queryByRole("radio", { name: m["export.missing.omit"]() })).toBeNull();
  });

  it("offers the same-format copy only when listed and hides the layout and range for it", async () => {
    renderDialog({ targets: exportTargets("notes.docx") });
    await userEvent.click(screen.getByRole("radio", { name: new RegExp(m["export.format.sameFormat.title"]().replace(/[()]/g, "\\$&")) }));
    expect(screen.queryByRole("radio", { name: m["export.layout.bilingual"]() })).toBeNull();
    expect(screen.queryByRole("combobox", { name: m["export.range.label"]() })).toBeNull();
  });

  it("does not list the same-format copy for a pdf", () => {
    renderDialog();
    expect(screen.queryByText(m["export.format.sameFormat.title"]())).toBeNull();
  });

  it("shows progress and blocks a second export while exporting", () => {
    renderDialog({ phase: EXPORT_PHASE.EXPORTING });
    expect(screen.getByRole("status")).toHaveTextContent(m["export.progress"]());
    expect(submitButton()).toBeDisabled();
  });

  it("tells the reader the missing pages are being translated and how far it got", () => {
    renderDialog({ phase: EXPORT_PHASE.QUEUED, progress: { translated: 40, total: 120 } });
    expect(screen.getByRole("dialog", { name: m["export.queued.title"]() })).toBeInTheDocument();
    expect(screen.getByText(m["export.queued.body"]())).toBeInTheDocument();
    expect(screen.getByText(m["export.queued.progress"]({ translated: 40, total: 120 }))).toBeInTheDocument();
  });

  it("warns about paragraphs left in the original and shows the path when done", () => {
    renderDialog({ phase: EXPORT_PHASE.DONE, summary: { blocks: 40, untranslated: 7 }, path: "/home/ana/ddia.es.epub" });
    expect(screen.getByText(m["export.untranslated.title"]({ count: 7 }))).toBeInTheDocument();
    expect(screen.getByText("/home/ana/ddia.es.epub")).toBeInTheDocument();
  });

  it("does not warn when everything was translated", () => {
    renderDialog({ phase: EXPORT_PHASE.DONE, summary: { blocks: 40, untranslated: 0 }, path: "/x.md" });
    expect(screen.queryByText(m["export.untranslated.title"]({ count: 0 }))).toBeNull();
  });

  it("explains a failure and lets the reader try again", async () => {
    const { onRetry } = renderDialog({ phase: EXPORT_PHASE.FAILED, failure: "exportFailed" });
    expect(screen.getByText(m["export.error.title"]())).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: m["export.error.retry"]() }));
    expect(onRetry).toHaveBeenCalled();
  });
});
