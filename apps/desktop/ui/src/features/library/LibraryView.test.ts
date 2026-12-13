import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { BACKGROUND_STATUS } from "./background";
import { BADGE_LABEL } from "./library-mapping";
import LibraryView from "./LibraryView.svelte";
import { DOCUMENT_BADGE, SEGMENT, type LibraryDocument } from "./types";

const NOW = new Date(2026, 11, 12, 10, 0);

const DOCUMENTS: readonly LibraryDocument[] = [
  {
    id: "doc-1",
    title: "Foundations of Data Systems",
    currentPage: 42,
    pageCount: 590,
    hasPages: true,
    lastOpenedAt: new Date(2026, 11, 12, 8, 0),
    progress: { segments: [SEGMENT.LIT, SEGMENT.UNLIT], translatedPages: 180, complete: false },
  },
  {
    id: "doc-2",
    title: "Quarterly Research Report",
    badge: DOCUMENT_BADGE.WORD,
    currentPage: 12,
    pageCount: 24,
    hasPages: true,
    lastOpenedAt: new Date(2026, 11, 11, 18, 0),
  },
];

function renderLibrary(documents: readonly LibraryDocument[], extra: Record<string, unknown> = {}) {
  const onOpenDocument = vi.fn();
  const onSelectDocument = vi.fn();
  render(LibraryView, { documents, now: NOW, onOpenDocument, onSelectDocument, ...extra });
  return { onOpenDocument, onSelectDocument };
}

describe("LibraryView", () => {
  it("shows the empty state with open-document and sample-book actions", async () => {
    const user = userEvent.setup();
    const onOpenSample = vi.fn();
    const { onOpenDocument } = renderLibrary([], { onOpenSample });

    expect(screen.getByText(m["library.empty.title"]())).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["library.open"]() }));
    await user.click(screen.getByRole("button", { name: m["library.sample"]() }));

    expect(onOpenDocument).toHaveBeenCalledOnce();
    expect(onOpenSample).toHaveBeenCalledOnce();
  });

  it("offers no sample book when there is none to open", () => {
    renderLibrary([]);

    expect(screen.queryByRole("button", { name: m["library.sample"]() })).not.toBeInTheDocument();
  });

  it("lists each document with its size, position, format badge and translated pages", () => {
    renderLibrary(DOCUMENTS);

    const items = within(screen.getByRole("list", { name: m["library.list.label"]() })).getAllByRole("listitem");
    expect(items).toHaveLength(DOCUMENTS.length);
    expect(screen.getByText(m["library.item.readingPage"]({ position: 42 }))).toBeInTheDocument();
    expect(within(items[1] as HTMLElement).getByText(BADGE_LABEL[DOCUMENT_BADGE.WORD]())).toBeInTheDocument();
    const bar = screen.getByRole("progressbar", { name: m["library.item.progressLabel"]({ title: "Foundations of Data Systems" }) });
    expect(bar).toHaveAttribute("aria-valuenow", "180");
    expect(bar).toHaveAttribute("aria-valuemax", "590");
    expect(screen.getByText(m["library.status.pages"]({ count: 180 }))).toBeInTheDocument();
    expect(screen.queryByText(m["library.empty.title"]())).not.toBeInTheDocument();
  });

  it("selects a document when its entry is clicked", async () => {
    const user = userEvent.setup();
    const { onSelectDocument } = renderLibrary(DOCUMENTS);

    await user.click(screen.getByRole("button", { name: /Quarterly Research Report/ }));

    expect(onSelectDocument).toHaveBeenCalledExactlyOnceWith("doc-2");
  });

  it("filters the index by the header search and says when nothing matches", () => {
    const { unmount } = render(LibraryView, { documents: DOCUMENTS, now: NOW, query: "quarterly", onOpenDocument: vi.fn(), onSelectDocument: vi.fn() });

    expect(screen.getAllByRole("listitem")).toHaveLength(1);
    expect(screen.getByText("Quarterly Research Report")).toBeInTheDocument();
    unmount();

    render(LibraryView, { documents: DOCUMENTS, now: NOW, query: "zzz", onOpenDocument: vi.fn(), onSelectDocument: vi.fn() });
    expect(screen.getByText(m["library.filter.empty"]())).toBeInTheDocument();
  });
});

describe("LibraryView whole-document translation", () => {
  it("starts the translation from the entry without opening the book", async () => {
    const onSelectDocument = vi.fn();
    const onStartBackground = vi.fn();
    render(LibraryView, {
      documents: [{ id: "4", title: "Datos", currentPage: 1, pageCount: 9, hasPages: true, lastOpenedAt: NOW }],
      now: NOW,
      onOpenDocument: vi.fn(),
      onSelectDocument,
      onStartBackground,
      onPauseBackground: vi.fn(),
    });

    await userEvent.click(screen.getByRole("button", { name: m["background.action.start"]() }));

    expect(onStartBackground).toHaveBeenCalledWith("4");
    expect(onSelectDocument).not.toHaveBeenCalled();
  });

  it("pauses a running translation and shows it in the status line", async () => {
    const onPauseBackground = vi.fn();
    render(LibraryView, {
      documents: [
        {
          id: "4",
          title: "Datos",
          currentPage: 1,
          pageCount: 9,
          hasPages: true,
          lastOpenedAt: NOW,
          background: { status: BACKGROUND_STATUS.RUNNING, translated: 2, total: 9 },
        },
      ],
      now: NOW,
      onOpenDocument: vi.fn(),
      onSelectDocument: vi.fn(),
      onStartBackground: vi.fn(),
      onPauseBackground,
    });

    expect(screen.getByText(m["background.status.running"]())).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: m["background.action.pause"]() }));

    expect(onPauseBackground).toHaveBeenCalledWith("4");
  });

  it("exports a document from its entry", async () => {
    const user = userEvent.setup();
    const onExportDocument = vi.fn();
    renderLibrary(DOCUMENTS, { onExportDocument });

    await user.click(screen.getAllByRole("button", { name: m["library.item.export"]() })[0] as HTMLElement);

    expect(onExportDocument).toHaveBeenCalledWith("doc-1");
  });

  it("removes a document only after the confirmation and says the file stays on disk", async () => {
    const user = userEvent.setup();
    const onDeleteDocument = vi.fn();
    renderLibrary(DOCUMENTS, { onDeleteDocument });

    await user.click(screen.getAllByRole("button", { name: m["library.item.delete"]() })[0] as HTMLElement);
    const dialog = screen.getByRole("dialog", { name: m["library.delete.title"]({ title: "Foundations of Data Systems" }) });
    expect(dialog).toHaveTextContent(m["library.delete.body"]());
    expect(onDeleteDocument).not.toHaveBeenCalled();

    await user.click(within(dialog).getByRole("button", { name: m["library.delete.confirm"]() }));

    expect(onDeleteDocument).toHaveBeenCalledWith("doc-1");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("keeps the document when the removal is cancelled", async () => {
    const user = userEvent.setup();
    const onDeleteDocument = vi.fn();
    renderLibrary(DOCUMENTS, { onDeleteDocument });

    await user.click(screen.getAllByRole("button", { name: m["library.item.delete"]() })[1] as HTMLElement);
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: m["library.dialog.cancel"]() }));

    expect(onDeleteDocument).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("translates a document again after confirming that its translations are discarded", async () => {
    const user = userEvent.setup();
    const onRetranslateDocument = vi.fn();
    renderLibrary(DOCUMENTS, { onRetranslateDocument });

    await user.click(screen.getAllByRole("button", { name: m["library.item.retranslate"]() })[1] as HTMLElement);
    const dialog = screen.getByRole("dialog", { name: m["library.retranslate.title"]({ title: "Quarterly Research Report" }) });
    expect(dialog).toHaveTextContent(m["library.retranslate.body"]());

    await user.click(within(dialog).getByRole("button", { name: m["library.retranslate.confirm"]() }));

    expect(onRetranslateDocument).toHaveBeenCalledWith("doc-2");
  });

  it("offers no removal or retranslation when the screen cannot do them", () => {
    renderLibrary(DOCUMENTS);

    expect(screen.queryByRole("button", { name: m["library.item.delete"]() })).toBeNull();
    expect(screen.queryByRole("button", { name: m["library.item.retranslate"]() })).toBeNull();
  });

  it("reports damaged pages with their numbers and retries them with OCR", async () => {
    const user = userEvent.setup();
    const onRetryDamaged = vi.fn();
    const damaged = { ...DOCUMENTS[0], health: { scannedPages: [], damagedPages: [88, 89, 90] } } as LibraryDocument;
    renderLibrary([damaged], { onRetryDamaged });

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent(m["library.health.damagedTitle"]({ count: 3 }));
    expect(alert).toHaveTextContent(m["library.health.damagedBody"]({ count: 3, pages: "88, 89, and 90" }));
    await user.click(within(alert).getByRole("button", { name: m["library.health.retry"]() }));

    expect(onRetryDamaged).toHaveBeenCalledWith("doc-1");
  });

  it("notes how many pages are scanned and shows no alert when none are damaged", () => {
    const scanned = { ...DOCUMENTS[0], health: { scannedPages: [1, 2], damagedPages: [] } } as LibraryDocument;
    renderLibrary([scanned]);

    expect(screen.getByText(m["library.health.scanned"]({ count: 2 }))).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

