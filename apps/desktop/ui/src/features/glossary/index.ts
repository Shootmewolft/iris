export { default as GlossaryScreen } from "./GlossaryScreen.svelte";
export { default as PageGlossary } from "./PageGlossary.svelte";
export { default as TermForm } from "./TermForm.svelte";
export { GlossaryState, type RecentChange } from "./glossary.svelte";
export {
  EMPTY_TERM,
  TERM_SCOPE,
  isBlankTerm,
  rowsMatching,
  toDocumentNumber,
  toGlossaryRow,
  toTermDraft,
  type GlossaryRow,
  type TermScope,
  type TermValues,
} from "./glossary-mapping";
