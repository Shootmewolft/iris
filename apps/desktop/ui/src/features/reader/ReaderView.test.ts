import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import ReaderView from "./ReaderView.svelte";
import { PAGE_IMAGE_STATUS } from "./page-image";
import { READING_MODE, type ReadingMode } from "./reading-mode";
import { BLOCK_KIND, ENGINE_DEVICE, ENGINE_STATUS, ENGINE_TIER, PARAGRAPH_STATE, type ReaderParagraph } from "./types";

class StubResizeObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}

beforeAll(() => {
  vi.stubGlobal("ResizeObserver", StubResizeObserver);
});

afterAll(() => {
  vi.unstubAllGlobals();
});

const FIRST_SOURCE = "Writes are appended to the log.";
const FIRST_TRANSLATION = "Las escrituras se añaden al registro.";
const SECOND_SOURCE = "Reads scan the whole log.";
const SECOND_TRANSLATION = "Las lecturas recorren todo el registro.";
const IMAGE_URL = "data:image/png;base64,AAAA";

const PARAGRAPHS: readonly ReaderParagraph[] = [
  { id: "1", kind: BLOCK_KIND.TEXT, state: PARAGRAPH_STATE.TRANSLATED, sourceText: FIRST_SOURCE, translatedText: FIRST_TRANSLATION },
  { id: "2", kind: BLOCK_KIND.TEXT, state: PARAGRAPH_STATE.TRANSLATED, sourceText: SECOND_SOURCE, translatedText: SECOND_TRANSLATION },
];

function renderReader(mode: ReadingMode = READING_MODE.READING, extra: Record<string, unknown> = {}) {
  const callbacks = {
    onBack: vi.fn(),
    onPreviousPage: vi.fn(),
    onNextPage: vi.fn(),
    onRetryParagraph: vi.fn(),
    onModeChange: vi.fn(),
    onGoToPage: vi.fn(),
  };
  render(ReaderView, {
    documentTitle: "Foundations of Data Systems",
    section: { currentPage: 2, pageCount: 3 },
    paragraphs: PARAGRAPHS,
    sourceLang: "en",
    targetLang: "es",
    engine: { status: ENGINE_STATUS.READY, name: "LM Studio" },
    mode,
    pageImage: { status: PAGE_IMAGE_STATUS.READY, dataUrl: IMAGE_URL, widthPx: 512, heightPx: 724, regions: [] },
    ...callbacks,
    ...extra,
  });
  return { user: userEvent.setup(), ...callbacks };
}

describe("ReaderView shortcuts", () => {
  it("turns pages with the arrow keys", async () => {
    const { user, onNextPage, onPreviousPage } = renderReader();

    await user.keyboard("{ArrowRight}{ArrowLeft}");

    expect(onNextPage).toHaveBeenCalledOnce();
    expect(onPreviousPage).toHaveBeenCalledOnce();
  });

  it("toggles dual mode with M", async () => {
    const { user, onModeChange } = renderReader();

    await user.keyboard("m");

    expect(onModeChange).toHaveBeenCalledExactlyOnceWith(READING_MODE.DUAL);
  });

  it("moves between paragraphs with J and K and shows the original of the focused one with O", async () => {
    const { user } = renderReader();

    await user.keyboard("jj");
    expect(document.activeElement).toContainElement(screen.getByText(SECOND_TRANSLATION));

    await user.keyboard("o");
    expect(screen.getByText(SECOND_SOURCE)).toBeInTheDocument();
    expect(screen.queryByText(FIRST_SOURCE)).not.toBeInTheDocument();

    await user.keyboard("ko");
    expect(document.activeElement).toContainElement(screen.getByText(FIRST_TRANSLATION));
    expect(screen.getByText(FIRST_SOURCE)).toBeInTheDocument();
  });

  it("opens the command bar with Ctrl+K and goes to a typed page", async () => {
    const { user, onGoToPage } = renderReader();

    await user.keyboard("{Control>}k{/Control}");
    expect(screen.getByRole("dialog", { name: m["reader.palette.label"]() })).toBeInTheDocument();

    await user.keyboard("3{Enter}");

    expect(onGoToPage).toHaveBeenCalledExactlyOnceWith(3);
  });

  it("ignores shortcuts while typing in a field", async () => {
    const { user, onModeChange, onNextPage } = renderReader();
    const field = document.createElement("input");
    document.body.append(field);
    field.focus();

    await user.keyboard("m{ArrowRight}");

    expect(onModeChange).not.toHaveBeenCalled();
    expect(onNextPage).not.toHaveBeenCalled();
    field.remove();
  });
});

describe("ReaderView modes", () => {
  it("shows the original page next to the translation in dual mode", () => {
    renderReader(READING_MODE.DUAL);

    expect(screen.getByRole("img", { name: m["reader.page.alt"]({ page: 2 }) })).toHaveAttribute("src", IMAGE_URL);
    expect(screen.getByText(FIRST_TRANSLATION)).toBeInTheDocument();
  });

  it("pairs a paragraph with its place on the page under the pointer in dual mode", async () => {
    const { user } = renderReader(READING_MODE.DUAL, {
      pageImage: {
        status: PAGE_IMAGE_STATUS.READY,
        dataUrl: IMAGE_URL,
        widthPx: 512,
        heightPx: 724,
        regions: [
          { paragraphId: "1", x: 0.1, y: 0.1, width: 0.8, height: 0.1 },
          { paragraphId: "2", x: 0.1, y: 0.3, width: 0.8, height: 0.1 },
        ],
      },
    });
    const paired = () => screen.getAllByTestId("page-region").map((region) => region.dataset.paired);

    await user.hover(screen.getByText(SECOND_TRANSLATION));
    expect(paired()).toEqual(["false", "true"]);

    await user.hover(screen.getAllByTestId("page-region")[0] as HTMLElement);
    expect(screen.getByText(FIRST_TRANSLATION).closest("[data-paired]")).toHaveAttribute("data-paired", "true");
  });

  it("shows only the original page in original mode", () => {
    renderReader(READING_MODE.ORIGINAL);

    expect(screen.getByRole("img", { name: m["reader.page.alt"]({ page: 2 }) })).toBeInTheDocument();
    expect(screen.queryByText(FIRST_TRANSLATION)).not.toBeInTheDocument();
  });

  it("shows only the translation in reading mode", () => {
    renderReader(READING_MODE.READING);

    expect(screen.queryByRole("img", { name: m["reader.page.alt"]({ page: 2 }) })).not.toBeInTheDocument();
    expect(screen.getByText(FIRST_TRANSLATION)).toBeInTheDocument();
  });
});

describe("ReaderView tables, figures and export", () => {
  const TABLE_JSON = { header_rows: 1, rows: [[{ text: "Diseño" }], [{ text: "410" }]] };
  const BLOCKS: readonly ReaderParagraph[] = [
    {
      id: "5",
      kind: BLOCK_KIND.TABLE,
      state: PARAGRAPH_STATE.TRANSLATED,
      sourceText: JSON.stringify(TABLE_JSON),
      table: { source: { headerRows: 1, rows: TABLE_JSON.rows }, translation: { headerRows: 1, rows: TABLE_JSON.rows } },
    },
    { id: "6", kind: BLOCK_KIND.FIGURE, state: PARAGRAPH_STATE.TRANSLATED, sourceText: "" },
  ];

  function renderBlocks(overrides: Record<string, unknown> = {}) {
    const onExport = vi.fn();
    render(ReaderView, {
      documentTitle: "Foundations of Data Systems",
      section: { currentPage: 1, pageCount: 3 },
      paragraphs: BLOCKS,
      sourceLang: "en",
      targetLang: "es",
      engine: { status: ENGINE_STATUS.READY, name: "LM Studio" },
      onBack: vi.fn(),
      onPreviousPage: vi.fn(),
      onNextPage: vi.fn(),
      onRetryParagraph: vi.fn(),
      onExport,
      ...overrides,
    });
    return { user: userEvent.setup(), onExport };
  }

  it("renders table blocks as tables instead of paragraphs", () => {
    renderBlocks();
    expect(screen.getByRole("table", { name: m["reader.table.label"]() })).toBeInTheDocument();
    expect(screen.queryByText(JSON.stringify(TABLE_JSON))).toBeNull();
  });

  it("asks for the figure image through the loader", () => {
    const onFigureImage = vi.fn(() => new Promise(() => {}));
    renderBlocks({ onFigureImage });
    expect(screen.getByText(m["reader.figure.loading"]())).toBeInTheDocument();
  });

  it("opens the export with Ctrl+E", async () => {
    const { user, onExport } = renderBlocks();
    await user.keyboard("{Control>}e{/Control}");
    expect(onExport).toHaveBeenCalled();
  });
});

const CHAPTER = { number: 3, title: "Almacenamiento y recuperación", firstSection: 1, lastSection: 4, translated: false };

describe("ReaderView board layout", () => {
  it("names the chapter above its title and in the command bar position", () => {
    renderReader(READING_MODE.READING, {
      section: { currentPage: 2, pageCount: 3, chapterLabel: m["reader.chapter.label"]({ number: 3 }), title: CHAPTER.title },
      chapter: CHAPTER,
    });

    expect(screen.getByText(m["reader.chapter.label"]({ number: 3 }))).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 1, name: CHAPTER.title })).toBeInTheDocument();
    expect(screen.getByText(m["reader.topBar.chapterPosition"]({ chapter: 3, current: 2, total: 3 }))).toBeInTheDocument();
  });

  it("links the neighbour pages by number and says which pages ahead are ready", async () => {
    const { user, onPreviousPage, onNextPage } = renderReader(READING_MODE.READING, { ready: { first: 3, last: 3 } });
    const nav = screen.getByRole("navigation", { name: m["reader.section.pagesNav"]() });

    await user.click(within(nav).getByRole("button", { name: m["reader.section.pageLink"]({ page: 1 }) }));
    await user.click(within(nav).getByRole("button", { name: m["reader.section.pageLink"]({ page: 3 }) }));

    expect(onPreviousPage).toHaveBeenCalledOnce();
    expect(onNextPage).toHaveBeenCalledOnce();
    expect(within(nav).getByText(m["reader.section.readyOne"]({ page: 3 }))).toBeInTheDocument();
    expect(screen.getByText(m["reader.bottomBar.readyOne"]({ page: 3 }))).toBeInTheDocument();
  });

  it("shows where the engine runs and how far ahead it is, not a status chip in the top bar", () => {
    renderReader(READING_MODE.READING, {
      engine: { status: ENGINE_STATUS.READY, name: "Qwen", tier: ENGINE_TIER.HIGH, device: ENGINE_DEVICE.GPU },
      ready: { first: 3, last: 7 },
    });

    const motor = screen.getByRole("status", { name: m["reader.engine.title"]() });
    expect(motor).toHaveTextContent(m["reader.engine.tierOnDevice"]({ tier: m["reader.engine.tier.high"](), device: m["reader.engine.device.gpu"]() }));
    expect(motor).toHaveTextContent(m["reader.engine.aheadMany"]({ count: 5 }));
    expect(within(screen.getByRole("banner")).queryByText("Qwen", { exact: false })).not.toBeInTheDocument();
  });

  it("translates the current chapter now with Ctrl+T", async () => {
    const onTranslateChapter = vi.fn();
    const { user } = renderReader(READING_MODE.READING, { chapter: CHAPTER, onTranslateChapter });

    await user.keyboard("{Control>}t{/Control}");

    expect(onTranslateChapter).toHaveBeenCalledOnce();
  });

  it("labels the translation pane as scrolled in sync in dual mode", () => {
    renderReader(READING_MODE.DUAL, { ticks: [{ firstPage: 1, lastPage: 1, lit: true, current: true }] });

    expect(screen.getByText(m["reader.dual.translationLabel"]())).toBeInTheDocument();
    expect(screen.queryByRole("navigation", { name: m["reader.minimap.label"]() })).not.toBeInTheDocument();
  });
});
