import { m } from "../../shared/i18n";
import type { SectionOverviewDto, SectionProgressDto } from "../../shared/ipc";

export interface OutlineChapter {
  readonly id: string;
  readonly page: number;
  readonly title: string;
  readonly translated: boolean;
}

export interface MinimapTick {
  readonly firstPage: number;
  readonly lastPage: number;
  readonly lit: boolean;
  readonly current: boolean;
  readonly label?: string;
}

const PROGRESS_KIND = {
  KNOWN: "known",
  UNKNOWN: "unknown",
} as const satisfies Record<string, SectionProgressDto["kind"]>;

export const MINIMAP_MAX_TICKS = 60;
export const MINIMAP_LABEL_SPACING = 4;
const PAGE_OFFSET = 1;
const MIN_BUCKET_SIZE = 1;
const LAST_OFFSET = 1;

function pageOf(section: SectionOverviewDto): number {
  return section.section + PAGE_OFFSET;
}

export function isSectionTranslated(progress: SectionProgressDto): boolean {
  return progress.kind === PROGRESS_KIND.KNOWN && progress.translated >= progress.translatable;
}

export function toOutline(sections: readonly SectionOverviewDto[]): OutlineChapter[] {
  return sections.flatMap((section) =>
    section.headings.map((heading) => ({
      id: String(heading.blockId),
      page: pageOf(section),
      title: heading.translation ?? heading.text,
      translated: isSectionTranslated(section.progress),
    })),
  );
}

function firstHeadingTitle(bucket: readonly SectionOverviewDto[]): string | undefined {
  const heading = bucket.flatMap((section) => section.headings)[0];
  return heading ? (heading.translation ?? heading.text) : undefined;
}

function pagesPerTick(sectionCount: number, maxTicks: number): number {
  return Math.max(MIN_BUCKET_SIZE, Math.ceil(sectionCount / maxTicks));
}

export function toMinimap(
  sections: readonly SectionOverviewDto[],
  currentPage: number,
  maxTicks: number = MINIMAP_MAX_TICKS,
  labelSpacing: number = MINIMAP_LABEL_SPACING,
): MinimapTick[] {
  const bucketSize = pagesPerTick(sections.length, maxTicks);
  const ticks: MinimapTick[] = [];
  let lastLabelIndex: number | undefined;
  for (let start = 0; start < sections.length; start += bucketSize) {
    const bucket = sections.slice(start, start + bucketSize);
    const first = bucket[0];
    const last = bucket[bucket.length - LAST_OFFSET];
    if (first === undefined || last === undefined) {
      continue;
    }
    const firstPage = pageOf(first);
    const lastPage = pageOf(last);
    const title = firstHeadingTitle(bucket);
    const index = ticks.length;
    const roomForLabel = lastLabelIndex === undefined || index - lastLabelIndex >= labelSpacing;
    const label = title !== undefined && roomForLabel ? title : undefined;
    if (label !== undefined) {
      lastLabelIndex = index;
    }
    ticks.push({
      firstPage,
      lastPage,
      lit: bucket.every((section) => isSectionTranslated(section.progress)),
      current: currentPage >= firstPage && currentPage <= lastPage,
      label,
    });
  }
  return ticks;
}

export function minimapSummary(sections: readonly SectionOverviewDto[], currentPage: number, maxTicks: number = MINIMAP_MAX_TICKS): string {
  const translated = sections.filter((section) => isSectionTranslated(section.progress)).length;
  const pages = pagesPerTick(sections.length, maxTicks);
  return pages === MIN_BUCKET_SIZE
    ? m["reader.minimap.summaryOne"]({ page: currentPage, translated })
    : m["reader.minimap.summary"]({ page: currentPage, pages, translated });
}

export function tickLabel(tick: MinimapTick): string {
  if (tick.firstPage === tick.lastPage) {
    return tick.lit ? m["reader.minimap.pageTranslated"]({ page: tick.firstPage }) : m["reader.minimap.pagePending"]({ page: tick.firstPage });
  }
  const range = { first: tick.firstPage, last: tick.lastPage };
  return tick.lit ? m["reader.minimap.rangeTranslated"](range) : m["reader.minimap.rangePending"](range);
}
