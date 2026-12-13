import type { SectionOverviewDto } from "../../shared/ipc";
import { isSectionTranslated } from "./overview-mapping";
import type { PageRange, ReaderChapter } from "./types";

const PAGE_OFFSET = 1;
const NEXT = 1;
const LAST_OFFSET = 1;

export function readyAhead(sections: readonly SectionOverviewDto[], currentPage: number): PageRange | undefined {
  const start = sections.findIndex((section) => section.section + PAGE_OFFSET === currentPage + NEXT);
  if (start < 0) {
    return undefined;
  }
  let last: number | undefined;
  for (const section of sections.slice(start)) {
    if (!isSectionTranslated(section.progress)) {
      break;
    }
    last = section.section + PAGE_OFFSET;
  }
  return last === undefined ? undefined : { first: currentPage + NEXT, last };
}

interface PlacedHeading {
  readonly section: number;
  readonly title: string;
}

function placedHeadings(sections: readonly SectionOverviewDto[]): PlacedHeading[] {
  return sections.flatMap((section) =>
    section.headings.map((heading) => ({ section: section.section, title: heading.translation ?? heading.text })),
  );
}

const NOT_FOUND = -1;

function lastIndexAtOrBefore(headings: readonly PlacedHeading[], section: number): number {
  let found = NOT_FOUND;
  headings.forEach((heading, index) => {
    if (heading.section <= section) {
      found = index;
    }
  });
  return found;
}

function chapterIndexFor(headings: readonly PlacedHeading[], section: number): number {
  const startingHere = headings.findIndex((heading) => heading.section === section);
  return startingHere === NOT_FOUND ? lastIndexAtOrBefore(headings, section) : startingHere;
}

export function currentChapter(sections: readonly SectionOverviewDto[], currentPage: number): ReaderChapter | undefined {
  const headings = placedHeadings(sections);
  const currentSection = currentPage - PAGE_OFFSET;
  const index = chapterIndexFor(headings, currentSection);
  const start = headings[index];
  const finalSection = sections[sections.length - LAST_OFFSET]?.section;
  if (start === undefined || finalSection === undefined) {
    return undefined;
  }
  const next = headings[index + NEXT];
  const lastSection = next === undefined ? finalSection : Math.max(start.section, next.section - NEXT);
  const covered = sections.filter((section) => section.section >= start.section && section.section <= lastSection);
  return {
    number: index + NEXT,
    title: start.title,
    firstSection: start.section,
    lastSection,
    translated: covered.every((section) => isSectionTranslated(section.progress)),
  };
}
