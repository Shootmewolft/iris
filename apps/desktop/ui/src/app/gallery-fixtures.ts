import type { DetectedServer } from "../features/engines";
import { LOCAL_SERVER_KIND } from "../features/engines";
import { DOCUMENT_BADGE, SECTION_PROGRESS_KIND, toLibraryProgress, type LibraryDocument } from "../features/library";
import type { SectionProgressDto } from "../shared/ipc";
import { BLOCK_KIND, ENGINE_STATUS, PARAGRAPH_STATE, type ReaderEngine, type ReaderParagraph, type ReaderSection } from "../features/reader";

const DAY_IN_MS = 86_400_000;
const TRANSLATED_SECTION: SectionProgressDto = { kind: SECTION_PROGRESS_KIND.KNOWN, translated: 1, translatable: 1 };
const PENDING_SECTION: SectionProgressDto = { kind: SECTION_PROGRESS_KIND.KNOWN, translated: 0, translatable: 1 };
const UNREAD_SECTION: SectionProgressDto = { kind: SECTION_PROGRESS_KIND.UNKNOWN };
const FOUNDATIONS_TRANSLATED = 180;
const PROBABILITY_TRANSLATED = 20;

function gallerySections(count: number, translated: number, rest: SectionProgressDto): SectionProgressDto[] {
  return Array.from({ length: count }, (_, index) => (index < translated ? TRANSLATED_SECTION : rest));
}
const now = Date.now();

export const GALLERY_DOCUMENTS: readonly LibraryDocument[] = [
  {
    id: "doc-foundations",
    title: "Foundations of Data Systems",
    currentPage: 42,
    pageCount: 590,
    hasPages: true,
    lastOpenedAt: new Date(now),
    progress: toLibraryProgress(gallerySections(590, FOUNDATIONS_TRANSLATED, PENDING_SECTION)),
  },
  {
    id: "doc-report",
    title: "Quarterly Research Report",
    badge: DOCUMENT_BADGE.WORD,
    currentPage: 3,
    pageCount: 24,
    hasPages: true,
    lastOpenedAt: new Date(now - 3 * DAY_IN_MS),
    progress: toLibraryProgress(gallerySections(24, 24, TRANSLATED_SECTION)),
  },
  {
    id: "doc-probability",
    title: "Notes on Probability",
    currentPage: 12,
    pageCount: 268,
    hasPages: true,
    lastOpenedAt: new Date(now - DAY_IN_MS),
    progress: toLibraryProgress(gallerySections(268, PROBABILITY_TRANSLATED, UNREAD_SECTION)),
  },
];

export const GALLERY_SOURCE_LANG = "en";
export const GALLERY_TARGET_LANG = "es";
export const GALLERY_TARGET_LANGUAGES: readonly string[] = ["es", "en", "fr", "de", "pt", "it"];

export const GALLERY_DOCUMENT_TITLE = "Foundations of Data Systems";

export const GALLERY_SECTION: ReaderSection = {
  chapterLabel: "Capítulo 3",
  title: "Almacenamiento y recuperación",
  currentPage: 42,
  pageCount: 590,
};

export const GALLERY_ENGINE: ReaderEngine = { status: ENGINE_STATUS.READY, name: "LM Studio · qwen-7b" };

export const GALLERY_PARAGRAPHS: readonly ReaderParagraph[] = [
  {
    id: "p1",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.TRANSLATED,
    sourceText: "On the most fundamental level, a storage system needs to do two things: when you give it some data, it should store the data, and when you ask it again later, it should give the data back to you.",
    translatedText: "En el nivel más básico, un sistema de almacenamiento hace dos cosas: guarda los datos que le das y te los devuelve cuando se los pides.",
  },
  {
    id: "p2",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.EDITED,
    sourceText: "To choose a storage engine well, it helps to understand roughly what happens under the hood.",
    translatedText: "Para elegir bien un motor de almacenamiento conviene entender, a grandes rasgos, qué ocurre por dentro.",
  },
  {
    id: "p3",
    kind: BLOCK_KIND.HEADING,
    state: PARAGRAPH_STATE.TRANSLATED,
    sourceText: "Data Structures That Power Your Database",
    translatedText: "Estructuras de datos que impulsan tu base de datos",
  },
  {
    id: "p4",
    kind: BLOCK_KIND.CODE,
    state: PARAGRAPH_STATE.TRANSLATED,
    sourceText: "db_set () {\n  echo \"$1,$2\" >> database\n}",
  },
  {
    id: "p5",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.STALE,
    sourceText: "These two functions implement a key-value store.",
    translatedText: "Estas dos funciones implementan un almacén clave-valor.",
  },
  {
    id: "p6",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.TRANSLATING,
    sourceText: "Many databases rely on a log: an append-only file where every new write is added to the end.",
  },
  {
    id: "p7",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.ERROR,
    sourceText: "Real databases have more issues to deal with, such as concurrency control and reclaiming disk space.",
  },
  {
    id: "p8",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.QUEUED,
    sourceText: "An index is an additional structure derived from the primary data, kept to make reads faster.",
  },
];

export const GALLERY_SERVERS: readonly DetectedServer[] = [
  { id: "lm-studio", kind: LOCAL_SERVER_KIND.LM_STUDIO, host: "localhost:1234", reachable: true, models: ["qwen2.5-7b-instruct", "llama-3.1-8b-instruct", "gemma-2-9b-it"] },
  { id: "ollama", kind: LOCAL_SERVER_KIND.OLLAMA, host: "localhost:11434", reachable: false, models: [] },
];

export const GALLERY_PICKED_GGUF = "/home/reader/models/qwen2.5-7b-instruct-q4_k_m.gguf";
