export interface ScrollSource {
  readonly scrollTop: number;
  readonly scrollHeight: number;
  readonly clientHeight: number;
}

export type ScrollTarget = Pick<ScrollSource, "scrollHeight" | "clientHeight">;

const TOP = 0;

export function syncedScrollTop(source: ScrollSource, target: ScrollTarget): number {
  const sourceRange = source.scrollHeight - source.clientHeight;
  const targetRange = target.scrollHeight - target.clientHeight;
  if (sourceRange <= TOP || targetRange <= TOP) {
    return TOP;
  }
  return Math.round((source.scrollTop / sourceRange) * targetRange);
}
