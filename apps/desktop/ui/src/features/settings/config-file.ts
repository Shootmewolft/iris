const LINE_BREAK = "\n";
const COMMENT_MARK = "#";
const SECTION_OPEN = "[";

export const CONFIG_LINE_KIND = {
  COMMENT: "comment",
  SECTION: "section",
  ENTRY: "entry",
} as const;

export type ConfigLineKind = (typeof CONFIG_LINE_KIND)[keyof typeof CONFIG_LINE_KIND];

export interface ConfigLine {
  readonly text: string;
  readonly kind: ConfigLineKind;
  readonly changed: boolean;
}

function splitLines(text: string): string[] {
  const lines = text.split(LINE_BREAK);
  if (lines.at(-1) === "") lines.pop();
  return lines;
}

export function changedLineIndex(previous: string | null, next: string): number | null {
  if (previous === null) return null;
  const before = splitLines(previous);
  const after = splitLines(next);
  let prefix = 0;
  while (prefix < before.length && prefix < after.length && before[prefix] === after[prefix]) {
    prefix += 1;
  }
  let suffix = 0;
  while (
    suffix < before.length - prefix &&
    suffix < after.length - prefix &&
    before[before.length - 1 - suffix] === after[after.length - 1 - suffix]
  ) {
    suffix += 1;
  }
  const lastChanged = after.length - suffix - 1;
  return lastChanged >= prefix ? lastChanged : null;
}

function kindOf(line: string): ConfigLineKind {
  const trimmed = line.trimStart();
  if (trimmed.startsWith(COMMENT_MARK)) return CONFIG_LINE_KIND.COMMENT;
  if (trimmed.startsWith(SECTION_OPEN)) return CONFIG_LINE_KIND.SECTION;
  return CONFIG_LINE_KIND.ENTRY;
}

export function configLines(text: string, changed: number | null): ConfigLine[] {
  return splitLines(text).map((line, index) => ({ text: line, kind: kindOf(line), changed: index === changed }));
}
