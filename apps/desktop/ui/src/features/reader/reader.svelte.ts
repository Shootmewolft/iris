import type { UnlistenFn } from "@tauri-apps/api/event";
import { SvelteMap } from "svelte/reactivity";
import { ERROR_CODE, commands, errorCodeOf, events, type BlockDto, type BlockRegionDto, type DocumentOverviewDto, type PageImageDto, type SectionDto } from "../../shared/ipc";
import { toGlossaryRow, toTermDraft, type GlossaryRow, type TermValues } from "../glossary";
import type { PaletteTerm } from "./command-palette";
import { retranslateFailureFor, type RetranslateOutcome } from "./edit-paragraph";
import { MAX_CACHED_PAGE_IMAGES, PAGE_IMAGE_STATUS, pageImageKey, toPageRegion, type PageImage } from "./page-image";
import { applyDone, applyFailed, applyQueued, applyStarted, toParagraphs } from "./reader-mapping";
import { READING_MODE, toggledDualMode, type ReadingMode } from "./reading-mode";
import type { ReaderChapter, ReaderParagraph } from "./types";

export const OVERVIEW_REFRESH_MS = 1_500;

export class ReaderSession {
  mode = $state<ReadingMode>(READING_MODE.READING);
  readonly pageImages = new SvelteMap<string, PageImage>();
}

export const readerSession = new ReaderSession();

export class ReaderState {
  section = $state<SectionDto | null>(null);
  overview = $state<DocumentOverviewDto | null>(null);
  failed = $state(false);
  locked = $state(false);
  wrongPassword = $state(false);
  unlocking = $state(false);
  pageGlossary = $state<readonly GlossaryRow[]>([]);
  glossaryTerms = $state<readonly PaletteTerm[]>([]);
  paragraphs: readonly ReaderParagraph[] = $derived(toParagraphs(this.section?.blocks ?? [], this.section?.ocrFlagBelow ?? null));
  #unlisteners: UnlistenFn[] = [];
  #session: ReaderSession;
  #overviewTimer: ReturnType<typeof setTimeout> | undefined;

  constructor(session: ReaderSession = readerSession) {
    this.#session = session;
  }

  get mode(): ReadingMode {
    return this.#session.mode;
  }

  setMode(mode: ReadingMode): void {
    this.#session.mode = mode;
  }

  toggleDual(): void {
    this.#session.mode = toggledDualMode(this.#session.mode);
  }

  pageImage(documentId: number, section: number, widthPx: number): PageImage | undefined {
    return this.#session.pageImages.get(pageImageKey(documentId, section, widthPx));
  }

  async loadPageImage(documentId: number, section: number, widthPx: number): Promise<void> {
    const key = pageImageKey(documentId, section, widthPx);
    const images = this.#session.pageImages;
    const known = images.get(key);
    if (known && known.status !== PAGE_IMAGE_STATUS.FAILED) {
      return;
    }
    this.#storePageImage(key, { status: PAGE_IMAGE_STATUS.LOADING });
    try {
      const [image, regions] = await Promise.all([
        commands.sectionRender(documentId, section, widthPx),
        commands.sectionRegions(documentId, section).catch((): BlockRegionDto[] => []),
      ]);
      this.#storePageImage(key, {
        status: PAGE_IMAGE_STATUS.READY,
        ...image,
        regions: regions.flatMap(toPageRegion),
      });
    } catch {
      this.#storePageImage(key, { status: PAGE_IMAGE_STATUS.FAILED });
    }
  }

  async loadFigure(paragraphId: string, widthPx: number): Promise<PageImageDto | undefined> {
    const current = this.section;
    if (!current) {
      return undefined;
    }
    try {
      return await commands.figureRender(current.document.id, current.section, Number(paragraphId), widthPx);
    } catch {
      return undefined;
    }
  }

  async loadOverview(documentId: number): Promise<void> {
    try {
      const overview = await commands.documentOverview(documentId);
      if (this.section?.document.id === documentId) {
        this.overview = overview;
      }
    } catch {
      return;
    }
  }

  async listen(): Promise<void> {
    this.#unlisteners = await Promise.all([
      events.translationQueued.listen(({ payload }) => this.#update(payload.documentId, (blocks) => applyQueued(blocks, payload.blockId))),
      events.translationStarted.listen(({ payload }) => this.#update(payload.documentId, (blocks) => applyStarted(blocks, payload.blockId))),
      events.translationDone.listen(({ payload }) => {
        this.#update(payload.documentId, (blocks) => applyDone(blocks, payload.blockId, payload.display, payload.provenance));
        this.#scheduleOverviewRefresh(payload.documentId);
      }),
      events.translationFailed.listen(({ payload }) => this.#update(payload.documentId, (blocks) => applyFailed(blocks, payload.blockId, payload.failure))),
    ]);
  }

  stop(): void {
    this.#unlisteners.forEach((unlisten) => unlisten());
    this.#unlisteners = [];
    clearTimeout(this.#overviewTimer);
    this.#overviewTimer = undefined;
  }

  async open(documentId: number, section: number): Promise<void> {
    try {
      this.section = await commands.sectionGet(documentId, section);
      this.failed = false;
      this.locked = false;
      if (this.overview?.documentId !== documentId) {
        this.overview = null;
      }
      await this.loadOverview(documentId);
    } catch (error) {
      this.locked = errorCodeOf(error) === ERROR_CODE.ENCRYPTED_DOCUMENT;
      this.failed = !this.locked;
    }
  }

  async unlock(documentId: number, section: number, password: string): Promise<void> {
    this.unlocking = true;
    try {
      await commands.documentUnlock(documentId, password);
      this.wrongPassword = false;
      await this.open(documentId, section);
    } catch (error) {
      this.wrongPassword = errorCodeOf(error) === ERROR_CODE.WRONG_PASSWORD;
      this.failed = !this.wrongPassword;
      this.locked = this.wrongPassword;
    } finally {
      this.unlocking = false;
    }
  }

  async retry(blockId: number): Promise<void> {
    const current = this.section;
    if (!current) {
      return;
    }
    this.#update(current.document.id, (blocks) => applyQueued(blocks, blockId));
    await commands.blockRetranslate(current.document.id, current.section, blockId);
  }

  async translateBasic(blockId: number): Promise<void> {
    const current = this.section;
    if (!current) {
      return;
    }
    this.#update(current.document.id, (blocks) => applyQueued(blocks, blockId));
    try {
      await commands.blockTranslateBasic(current.document.id, current.section, blockId);
    } catch {
      return;
    }
  }

  async saveEdit(paragraphId: string, text: string): Promise<boolean> {
    const current = this.section;
    if (!current) {
      return false;
    }
    try {
      this.#replaceBlock(await commands.blockEdit(current.document.id, current.section, Number(paragraphId), text));
      return true;
    } catch {
      return false;
    }
  }

  async revertEdit(paragraphId: string): Promise<boolean> {
    const current = this.section;
    if (!current) {
      return false;
    }
    try {
      this.#replaceBlock(await commands.blockRevertEdit(current.document.id, current.section, Number(paragraphId)));
      return true;
    } catch {
      return false;
    }
  }

  async retranslateWith(paragraphId: string, instruction: string): Promise<RetranslateOutcome> {
    const current = this.section;
    if (!current) {
      return { failure: retranslateFailureFor(undefined) };
    }
    try {
      const proposal = await commands.blockRetranslateWithInstruction(current.document.id, current.section, Number(paragraphId), instruction);
      return { text: proposal.text };
    } catch (error) {
      return { failure: retranslateFailureFor(errorCodeOf(error)) };
    }
  }

  async retranslateDocument(): Promise<void> {
    const current = this.section;
    if (!current) {
      return;
    }
    const documentId = current.document.id;
    try {
      await commands.documentRetranslate(documentId);
    } catch {
      return;
    }
    await this.open(documentId, current.section);
  }

  async translateChapter(chapter: ReaderChapter): Promise<void> {
    const current = this.section;
    if (!current) {
      return;
    }
    const documentId = current.document.id;
    try {
      await commands.chapterTranslate(documentId, chapter.firstSection, chapter.lastSection);
    } catch {
      return;
    }
    await this.loadOverview(documentId);
  }

  async loadGlossary(documentId: number, section: number): Promise<void> {
    try {
      const [page, glossary] = await Promise.all([commands.glossaryPage(documentId, section), commands.glossaryList(documentId)]);
      this.pageGlossary = page.map(toGlossaryRow);
      this.glossaryTerms = glossary.entries.filter((entry) => !entry.overridden).map(toGlossaryRow).map(toPaletteTerm);
    } catch {
      return;
    }
  }

  async addTerm(values: TermValues): Promise<boolean> {
    const current = this.section;
    if (!current) {
      return false;
    }
    const documentId = current.document.id;
    try {
      const change = await commands.glossarySaveTerm(documentId, toTermDraft(values));
      if (change.requeued > 0) {
        await this.open(documentId, current.section);
      }
    } catch {
      return false;
    }
    await this.loadGlossary(documentId, current.section);
    return true;
  }

  #replaceBlock(block: BlockDto): void {
    this.#update(this.section?.document.id ?? NaN, (blocks) => blocks.map((known) => (known.id === block.id ? block : known)));
  }

  #storePageImage(key: string, image: PageImage): void {
    const images = this.#session.pageImages;
    images.delete(key);
    images.set(key, image);
    for (const oldest of images.keys()) {
      if (images.size <= MAX_CACHED_PAGE_IMAGES) {
        break;
      }
      images.delete(oldest);
    }
  }

  #scheduleOverviewRefresh(documentId: number): void {
    if (this.#overviewTimer !== undefined || this.section?.document.id !== documentId) {
      return;
    }
    this.#overviewTimer = setTimeout(() => {
      this.#overviewTimer = undefined;
      void this.loadOverview(documentId);
    }, OVERVIEW_REFRESH_MS);
  }

  #update(documentId: number, change: (blocks: SectionDto["blocks"]) => SectionDto["blocks"]): void {
    const current = this.section;
    if (current && current.document.id === documentId) {
      this.section = { ...current, blocks: change(current.blocks) };
    }
  }
}

function toPaletteTerm(row: GlossaryRow): PaletteTerm {
  return { source: row.source, translation: row.translation, paragraphs: row.paragraphs };
}
