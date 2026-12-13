import type { BlockDto, BlockKindDto, BlockStateDto, DisplayDto, FailureDto, ProvenanceDto } from "../../shared/ipc";
import { parseTableGrid } from "./table-grid";
import { BLOCK_KIND, PARAGRAPH_STATE, type BlockKind, type ParagraphState, type ReaderParagraph, type ReaderTable } from "./types";

const BLOCK_STATE = {
  UNTRANSLATABLE: "untranslatable",
  QUEUED: "queued",
  TRANSLATING: "translating",
  DONE: "done",
  FAILED: "failed",
} as const satisfies Record<string, BlockStateDto>;

const DISPLAY_KIND = {
  SOURCE: "source",
  TRANSLATED: "translated",
  EDITED: "edited",
  STALE: "stale",
} as const satisfies Record<string, DisplayDto["kind"]>;

const KIND_FOR: Record<BlockKindDto, BlockKind> = {
  heading: BLOCK_KIND.HEADING,
  paragraph: BLOCK_KIND.TEXT,
  listItem: BLOCK_KIND.TEXT,
  caption: BLOCK_KIND.TEXT,
  footnote: BLOCK_KIND.TEXT,
  quote: BLOCK_KIND.TEXT,
  table: BLOCK_KIND.TABLE,
  figure: BLOCK_KIND.FIGURE,
  reference: BLOCK_KIND.TEXT,
  code: BLOCK_KIND.CODE,
  formula: BLOCK_KIND.CODE,
};

const STATE_FOR_DISPLAY: Record<DisplayDto["kind"], ParagraphState> = {
  [DISPLAY_KIND.SOURCE]: PARAGRAPH_STATE.TRANSLATED,
  [DISPLAY_KIND.TRANSLATED]: PARAGRAPH_STATE.TRANSLATED,
  [DISPLAY_KIND.EDITED]: PARAGRAPH_STATE.EDITED,
  [DISPLAY_KIND.STALE]: PARAGRAPH_STATE.STALE,
};

function paragraphState(block: BlockDto): ParagraphState {
  if (block.state === BLOCK_STATE.FAILED) {
    return PARAGRAPH_STATE.ERROR;
  }
  if (block.display.kind === DISPLAY_KIND.STALE && block.state !== BLOCK_STATE.TRANSLATING) {
    return PARAGRAPH_STATE.STALE;
  }
  if (block.state === BLOCK_STATE.QUEUED) {
    return PARAGRAPH_STATE.QUEUED;
  }
  if (block.state === BLOCK_STATE.TRANSLATING) {
    return PARAGRAPH_STATE.TRANSLATING;
  }
  return STATE_FOR_DISPLAY[block.display.kind];
}

function translatedText(display: DisplayDto): string | undefined {
  return display.kind === DISPLAY_KIND.SOURCE ? undefined : display.text;
}

const CAPTION_KIND = "caption" satisfies BlockKindDto;
const NEXT = 1;

function tableOf(block: BlockDto, translated: string | undefined): ReaderTable | undefined {
  if (KIND_FOR[block.kind] !== BLOCK_KIND.TABLE) {
    return undefined;
  }
  const source = parseTableGrid(block.source);
  if (source === undefined) {
    return undefined;
  }
  return { source, translation: translated === undefined ? undefined : parseTableGrid(translated) };
}

export function toParagraph(block: BlockDto): ReaderParagraph {
  const translated = translatedText(block.display);
  const table = tableOf(block, translated);
  const kind = KIND_FOR[block.kind];
  return {
    id: String(block.id),
    kind: kind === BLOCK_KIND.TABLE && table === undefined ? BLOCK_KIND.TEXT : kind,
    state: paragraphState(block),
    sourceText: block.source,
    translatedText: translated,
    provenance: block.provenance ?? undefined,
    table,
    failure: block.failure ?? undefined,
    editedAt: block.editedAt ?? undefined,
  };
}

function captionText(block: BlockDto | undefined): string | undefined {
  if (block?.kind !== CAPTION_KIND) {
    return undefined;
  }
  return translatedText(block.display) ?? block.source;
}

export function lowOcrConfidence(confidence: number | null | undefined, flagBelow: number | null): number | undefined {
  if (confidence === null || confidence === undefined || flagBelow === null) {
    return undefined;
  }
  return confidence < flagBelow ? confidence : undefined;
}

export function toParagraphs(blocks: readonly BlockDto[], ocrFlagBelow: number | null = null): ReaderParagraph[] {
  return blocks.map((block, index) => {
    const paragraph = { ...toParagraph(block), lowOcrConfidence: lowOcrConfidence(block.ocrConfidence, ocrFlagBelow) };
    if (paragraph.kind !== BLOCK_KIND.FIGURE) {
      return paragraph;
    }
    return { ...paragraph, figureAlt: captionText(blocks[index + NEXT]) ?? captionText(blocks[index - NEXT]) };
  });
}

function updateBlock(blocks: readonly BlockDto[], blockId: number, change: Partial<BlockDto>): BlockDto[] {
  return blocks.map((block) => (block.id === blockId ? { ...block, ...change } : block));
}

export function applyStarted(blocks: readonly BlockDto[], blockId: number): BlockDto[] {
  return updateBlock(blocks, blockId, { state: BLOCK_STATE.TRANSLATING, failure: null });
}

export function applyDone(
  blocks: readonly BlockDto[],
  blockId: number,
  display: DisplayDto,
  provenance: ProvenanceDto | null,
): BlockDto[] {
  return updateBlock(blocks, blockId, { state: BLOCK_STATE.DONE, display, failure: null, provenance });
}

export function applyFailed(blocks: readonly BlockDto[], blockId: number, failure: FailureDto): BlockDto[] {
  return updateBlock(blocks, blockId, { state: BLOCK_STATE.FAILED, failure });
}

export function applyQueued(blocks: readonly BlockDto[], blockId: number): BlockDto[] {
  return updateBlock(blocks, blockId, { state: BLOCK_STATE.QUEUED, failure: null });
}
