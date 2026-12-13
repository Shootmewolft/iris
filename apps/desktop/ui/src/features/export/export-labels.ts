import { m } from "../../shared/i18n";
import { EXPORT_LAYOUT, EXPORT_TARGET, MISSING_POLICY, type ExportLayout, type ExportTarget, type MissingPolicy } from "./export-options";

export const TARGET_LABEL: Record<ExportTarget, { readonly title: () => string; readonly description: () => string }> = {
  [EXPORT_TARGET.MARKDOWN]: { title: () => m["export.format.markdown.title"](), description: () => m["export.format.markdown.description"]() },
  [EXPORT_TARGET.HTML]: { title: () => m["export.format.html.title"](), description: () => m["export.format.html.description"]() },
  [EXPORT_TARGET.EPUB]: { title: () => m["export.format.epub.title"](), description: () => m["export.format.epub.description"]() },
  [EXPORT_TARGET.PDF]: { title: () => m["export.format.pdf.title"](), description: () => m["export.format.pdf.description"]() },
  [EXPORT_TARGET.SAME_FORMAT]: {
    title: () => m["export.format.sameFormat.title"](),
    description: () => m["export.format.sameFormat.description"](),
  },
};

export const LAYOUT_LABEL: Record<ExportLayout, () => string> = {
  [EXPORT_LAYOUT.TRANSLATION_ONLY]: () => m["export.layout.translationOnly"](),
  [EXPORT_LAYOUT.BILINGUAL]: () => m["export.layout.bilingual"](),
};

export const MISSING_LABEL: Record<MissingPolicy, () => string> = {
  [MISSING_POLICY.TRANSLATE_FIRST]: () => m["export.missing.translateFirst"](),
  [MISSING_POLICY.KEEP_ORIGINAL]: () => m["export.missing.keepOriginal"](),
  [MISSING_POLICY.OMIT]: () => m["export.missing.omit"](),
};
