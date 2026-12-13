import { m } from "../../shared/i18n";

const SINGLE = 1;

export function globalTabLabel(count: number): string {
  return count === SINGLE ? m["glossary.tabGlobalOne"]() : m["glossary.tabGlobal"]({ count });
}

export function requeuedLabel(count: number): string {
  return count === SINGLE ? m["glossary.change.requeuedOne"]() : m["glossary.change.requeued"]({ count });
}
