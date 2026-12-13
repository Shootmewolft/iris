import type { ExportFormatDto, ExportLayoutDto, SectionOverviewDto, commands } from "../../shared/ipc";

export type ExportOptionsDto = Parameters<typeof commands.documentExport>[1];
export type ExportRangeDto = ExportOptionsDto["range"];
export type MissingTranslationDto = ExportOptionsDto["missing"];

export const EXPORT_TARGET = {
  MARKDOWN: "markdown",
  HTML: "html",
  EPUB: "epub",
  PDF: "pdf",
  SAME_FORMAT: "sameFormat",
} as const;

export type ExportTarget = (typeof EXPORT_TARGET)[keyof typeof EXPORT_TARGET];
export type BookTarget = Exclude<ExportTarget, typeof EXPORT_TARGET.SAME_FORMAT>;

export const BOOK_TARGETS = [EXPORT_TARGET.MARKDOWN, EXPORT_TARGET.HTML, EXPORT_TARGET.EPUB, EXPORT_TARGET.PDF] as const satisfies readonly BookTarget[];

export const BOOK_FORMAT_FOR = {
  [EXPORT_TARGET.MARKDOWN]: "markdown",
  [EXPORT_TARGET.HTML]: "html",
  [EXPORT_TARGET.EPUB]: "epub",
  [EXPORT_TARGET.PDF]: "pdf",
} as const satisfies Record<BookTarget, ExportFormatDto>;

export const EXPORT_LAYOUT = {
  TRANSLATION_ONLY: "translationOnly",
  BILINGUAL: "bilingual",
} as const satisfies Record<string, ExportLayoutDto>;

export type ExportLayout = (typeof EXPORT_LAYOUT)[keyof typeof EXPORT_LAYOUT];

export const EXPORT_LAYOUT_ORDER = [EXPORT_LAYOUT.TRANSLATION_ONLY, EXPORT_LAYOUT.BILINGUAL] as const satisfies readonly ExportLayout[];

const BOOK_EXTENSION = {
  [EXPORT_TARGET.MARKDOWN]: "md",
  [EXPORT_TARGET.HTML]: "html",
  [EXPORT_TARGET.EPUB]: "epub",
  [EXPORT_TARGET.PDF]: "pdf",
} as const satisfies Record<BookTarget, string>;

const TRANSLATED_COPY_EXTENSIONS: ReadonlySet<string> = new Set(["docx", "epub"]);
const EXTENSION_SEPARATOR = ".";
const NOT_FOUND = -1;
const NEXT = 1;

function splitFileName(fileName: string): { stem: string; extension?: string } {
  const dot = fileName.lastIndexOf(EXTENSION_SEPARATOR);
  if (dot === NOT_FOUND || dot === 0) {
    return { stem: fileName };
  }
  return { stem: fileName.slice(0, dot), extension: fileName.slice(dot + NEXT).toLowerCase() };
}

export function translatedCopyExtension(fileName: string): string | undefined {
  const { extension } = splitFileName(fileName);
  return extension !== undefined && TRANSLATED_COPY_EXTENSIONS.has(extension) ? extension : undefined;
}

export function exportTargets(fileName: string): ExportTarget[] {
  return translatedCopyExtension(fileName) === undefined ? [...BOOK_TARGETS] : [...BOOK_TARGETS, EXPORT_TARGET.SAME_FORMAT];
}

export function extensionFor(target: ExportTarget, fileName: string): string | undefined {
  return target === EXPORT_TARGET.SAME_FORMAT ? translatedCopyExtension(fileName) : BOOK_EXTENSION[target];
}

export function exportFileName(fileName: string, targetLang: string, extension: string): string {
  return [splitFileName(fileName).stem, targetLang, extension].join(EXTENSION_SEPARATOR);
}

export interface ExportChapter {
  readonly number: number;
  readonly firstSection: number;
  readonly lastSection: number;
}

export const EXPORT_RANGE = {
  WHOLE_BOOK: "wholeBook",
  CHAPTER: "chapter",
  PAGES: "pages",
} as const;

export type ExportRangeChoice = (typeof EXPORT_RANGE)[keyof typeof EXPORT_RANGE];

export const RANGE_KIND = {
  WHOLE_BOOK: "wholeBook",
  SECTIONS: "sections",
} as const satisfies Record<string, ExportRangeDto["kind"]>;

export const MISSING_POLICY = {
  TRANSLATE_FIRST: "translateFirst",
  KEEP_ORIGINAL: "keepOriginalMarked",
  OMIT: "omit",
} as const;

export type MissingPolicy = (typeof MISSING_POLICY)[keyof typeof MISSING_POLICY];

export const MISSING_POLICY_ORDER = [MISSING_POLICY.TRANSLATE_FIRST, MISSING_POLICY.KEEP_ORIGINAL, MISSING_POLICY.OMIT] as const satisfies readonly MissingPolicy[];

export const MISSING_TRANSLATION_FOR = {
  [MISSING_POLICY.TRANSLATE_FIRST]: MISSING_POLICY.KEEP_ORIGINAL,
  [MISSING_POLICY.KEEP_ORIGINAL]: MISSING_POLICY.KEEP_ORIGINAL,
  [MISSING_POLICY.OMIT]: MISSING_POLICY.OMIT,
} as const satisfies Record<MissingPolicy, MissingTranslationDto>;

export interface RangeInput {
  readonly chapter?: ExportChapter;
  readonly firstPage: number;
  readonly lastPage: number;
  readonly pageCount: number;
}

const FIRST_PAGE = 1;
const PAGE_OFFSET = 1;
const PROGRESS_KNOWN = "known" satisfies SectionOverviewDto["progress"]["kind"];

export function exportRange(choice: ExportRangeChoice, input: RangeInput): ExportRangeDto | undefined {
  if (choice === EXPORT_RANGE.WHOLE_BOOK) {
    return { kind: RANGE_KIND.WHOLE_BOOK };
  }
  if (choice === EXPORT_RANGE.CHAPTER) {
    return input.chapter && { kind: RANGE_KIND.SECTIONS, first: input.chapter.firstSection, last: input.chapter.lastSection };
  }
  const valid =
    Number.isInteger(input.firstPage) &&
    Number.isInteger(input.lastPage) &&
    input.firstPage >= FIRST_PAGE &&
    input.firstPage <= input.lastPage &&
    input.lastPage <= input.pageCount;
  return valid ? { kind: RANGE_KIND.SECTIONS, first: input.firstPage - PAGE_OFFSET, last: input.lastPage - PAGE_OFFSET } : undefined;
}

function inRange(section: number, range: ExportRangeDto): boolean {
  return range.kind === RANGE_KIND.WHOLE_BOOK || (section >= range.first && section <= range.last);
}

function isTranslated(progress: SectionOverviewDto["progress"]): boolean {
  return progress.kind === PROGRESS_KNOWN && progress.translated >= progress.translatable;
}

export function missingPages(sections: readonly SectionOverviewDto[], range: ExportRangeDto): number {
  return sections.filter((section) => inRange(section.section, range) && !isTranslated(section.progress)).length;
}
