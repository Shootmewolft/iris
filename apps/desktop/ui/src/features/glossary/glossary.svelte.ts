import { commands, type DocumentGlossaryDto } from "../../shared/ipc";
import { TERM_SCOPE, rowIdOf, termRef, toGlossaryRow, toTermDraft, type GlossaryRow, type TermValues } from "./glossary-mapping";

export interface RecentChange {
  readonly rowId: string;
  readonly requeued: number;
}

export class GlossaryState {
  rows = $state<readonly GlossaryRow[]>([]);
  sourceLang = $state<string | undefined>(undefined);
  targetLang = $state<string | undefined>(undefined);
  loaded = $state(false);
  failed = $state(false);
  saveFailed = $state(false);
  recentChange = $state<RecentChange | undefined>(undefined);

  async load(documentId: number | null): Promise<void> {
    try {
      const glossary: DocumentGlossaryDto = documentId === null ? await commands.glossaryListGlobal() : await commands.glossaryList(documentId);
      this.rows = glossary.entries.map(toGlossaryRow);
      this.sourceLang = glossary.sourceLang;
      this.targetLang = glossary.targetLang;
      this.failed = false;
    } catch {
      this.failed = true;
    } finally {
      this.loaded = true;
    }
  }

  async save(documentId: number | null, values: TermValues, replacing?: GlossaryRow): Promise<boolean> {
    const scope = documentId === null ? TERM_SCOPE.GLOBAL : values.scope;
    const draft = toTermDraft({ ...values, scope }, replacing);
    try {
      const change = documentId === null ? await commands.glossarySaveGlobalTerm(draft) : await commands.glossarySaveTerm(documentId, draft);
      this.#changed({ rowId: rowIdOf(scope, draft.source), requeued: change.requeued });
    } catch {
      this.saveFailed = true;
      return false;
    }
    await this.load(documentId);
    return true;
  }

  async remove(documentId: number | null, row: GlossaryRow): Promise<boolean> {
    try {
      await (documentId === null ? commands.glossaryDeleteGlobalTerm(row.source) : commands.glossaryDeleteTerm(documentId, termRef(row)));
      this.#changed(undefined);
    } catch {
      this.saveFailed = true;
      return false;
    }
    await this.load(documentId);
    return true;
  }

  #changed(recent: RecentChange | undefined): void {
    this.saveFailed = false;
    this.recentChange = recent;
  }
}
