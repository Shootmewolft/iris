import { render, screen } from "@testing-library/svelte";
import { m } from "../../shared/i18n";
import { TERM_SCOPE, type GlossaryRow } from "./glossary-mapping";
import PageGlossary from "./PageGlossary.svelte";

const ROWS: GlossaryRow[] = [
  { id: "document:storage engine", source: "storage engine", translation: "motor de almacenamiento", scope: TERM_SCOPE.DOCUMENT, paragraphs: 2, overridden: false },
  { id: "global:log", source: "log", translation: undefined, scope: TERM_SCOPE.GLOBAL, paragraphs: 1, overridden: false },
];

describe("PageGlossary", () => {
  it("lists the terms of the page with the original in the source language", () => {
    render(PageGlossary, { rows: ROWS, sourceLang: "en", targetLang: "es" });

    expect(screen.getByRole("heading", { name: m["reader.glossary.onThisPage"]() })).toBeInTheDocument();
    expect(screen.getByText("storage engine")).toHaveAttribute("lang", "en");
    expect(screen.getByText("motor de almacenamiento")).toHaveAttribute("lang", "es");
    expect(screen.getByText(m["glossary.chip.keepOriginal"]())).toBeInTheDocument();
  });

  it("says when the page has no terms", () => {
    render(PageGlossary, { rows: [], sourceLang: "en", targetLang: "es" });

    expect(screen.getByText(m["reader.glossary.empty"]())).toBeInTheDocument();
    expect(screen.queryByRole("list")).not.toBeInTheDocument();
  });

  it("lists the terms as plain text without a link to manage the glossary", () => {
    render(PageGlossary, { rows: ROWS, sourceLang: "en", targetLang: "es" });

    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});
