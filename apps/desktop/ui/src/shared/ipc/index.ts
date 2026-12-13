import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  BlockDto_Serialize,
  CommandError,
  DiscoveredServerDto,
  DisplayDto,
  DocumentDto_Serialize,
  DocumentOverviewDto_Serialize,
  OutlineHeadingDto_Serialize,
  SectionOverviewDto_Serialize,
  EngineChoiceDto_Serialize,
  EngineStatusDto_Serialize,
  PageImageDto,
  SettingsDto_Serialize,
  ErrorCode,
  FailureDto,
  SectionDto_Serialize,
  HardwareDto_Serialize,
  ModelDto_Serialize,
  ModelsOverviewDto_Serialize,
  OnboardingStatusDto_Serialize,
} from "./bindings";

export { commands, events } from "./bindings";
export type {
  BlockKindDto,
  BlockRegionDto,
  BlockStateDto,
  CommandError,
  DiscoveredServerDto,
  DisplayDto,
  EngineOriginDto,
  EnginePhaseDto,
  ErrorCode,
  FailureDto,
  PromptStyleDto,
  ProvenanceDto,
  SectionProgressDto,
  DocumentHealthDto,
} from "./bindings";

export type BlockDto = BlockDto_Serialize;
export type DocumentDto = DocumentDto_Serialize;
export type SectionDto = SectionDto_Serialize;
export type EngineStatusDto = EngineStatusDto_Serialize;
export type EngineChoiceDto = EngineChoiceDto_Serialize;
export type SettingsDto = SettingsDto_Serialize;
export type DocumentOverviewDto = DocumentOverviewDto_Serialize;
export type SectionOverviewDto = SectionOverviewDto_Serialize;
export type OutlineHeadingDto = OutlineHeadingDto_Serialize;
export type { PageImageDto };
export type { DisplayDto as Display, FailureDto as Failure };
export type {
  DownloadFailureDto,
  GpuBackendDto,
  GpuKindDto,
  LanguagePairDto,
  ModelDownloadFailed,
  ModelDownloadProgressed,
  ModelFormatDto,
  ModelLicenseDto,
  ModelRoleDto,
  ModelStateDto,
  TierDto,
} from "./bindings";
export type ModelDto = ModelDto_Serialize;
export type ModelsOverviewDto = ModelsOverviewDto_Serialize;
export type HardwareDto = HardwareDto_Serialize;
export type OnboardingStatusDto = OnboardingStatusDto_Serialize;
export type {
  DocumentGlossaryDto,
  GlossaryChangeDto,
  GlossaryEntryDto,
  RenderingDto,
  RetranslationDto,
  TermRefDto,
  TermScopeDto,
} from "./bindings";
export type { TermDraftDto_Deserialize as TermDraftDto } from "./bindings";

export const ERROR_CODE = {
  ENCRYPTED_DOCUMENT: "encryptedDocument",
  WRONG_PASSWORD: "wrongPassword",
  MODEL_BUSY: "modelBusy",
  EMPTY_EDIT: "emptyEdit",
  ENGINE_UNREACHABLE: "engineUnreachable",
  RETRANSLATION_FAILED: "retranslationFailed",
  BLANK_GLOSSARY_TERM: "blankGlossaryTerm",
  NOT_A_BACKUP: "notABackup",
  BACKUP_FROM_NEWER_VERSION: "backupFromNewerVersion",
  BACKUP_FAILED: "backupFailed",
  EXPORT_FAILED: "exportFailed",
  EXPORT_UNSUPPORTED: "exportUnsupported",
  EMPTY_NOTE: "emptyNote",
  INVALID_SELECTION: "invalidSelection",
  NOTE_NOT_FOUND: "noteNotFound",
} as const satisfies Record<string, ErrorCode>;

const FILE_EXTENSIONS = {
  DOCUMENT: ["pdf", "docx", "epub", "odt", "md", "markdown", "txt", "html", "htm", "xhtml"],
  GGUF: ["gguf"],
  BACKUP: ["zip"],
} as const;

const BACKUP_FILE_NAME = "iris-backup.zip";

export function isCommandError(error: unknown): error is CommandError {
  return typeof error === "object" && error !== null && "code" in error && typeof error.code === "string";
}

export function errorCodeOf(error: unknown): ErrorCode | undefined {
  return isCommandError(error) ? error.code : undefined;
}

async function pickFile(extensions: readonly string[]): Promise<string | null> {
  const picked = await open({ multiple: false, directory: false, filters: [{ name: extensions.join(", "), extensions: [...extensions] }] });
  return typeof picked === "string" ? picked : null;
}

export function pickDocument(): Promise<string | null> {
  return pickFile(FILE_EXTENSIONS.DOCUMENT);
}

export function pickModel(): Promise<string | null> {
  return pickFile(FILE_EXTENSIONS.GGUF);
}

export function pickBackup(): Promise<string | null> {
  return pickFile(FILE_EXTENSIONS.BACKUP);
}

export function chooseBackupDestination(): Promise<string | null> {
  return save({
    defaultPath: BACKUP_FILE_NAME,
    filters: [{ name: FILE_EXTENSIONS.BACKUP.join(", "), extensions: [...FILE_EXTENSIONS.BACKUP] }],
  });
}

export async function pickFolder(): Promise<string | null> {
  const picked = await open({ multiple: false, directory: true });
  return typeof picked === "string" ? picked : null;
}

export type {
  AccelerationDto,
  ConfigFileDto,
  ProjectLinkDto,
  SettingsLimitsDto,
  SkipKindDto,
  ImageCacheLimitDto,
  OcrEngineDto,
  OcrFlagBelowDto,
} from "./bindings";
export type { AdvancedSettingsDto_Serialize as AdvancedSettingsDto } from "./bindings";
export type { PromptInfoDto_Serialize as PromptInfoDto, SettingsInfoDto_Serialize as SettingsInfoDto } from "./bindings";

export type { DiscoveredServerDto as DiscoveredServer };

export type { ExportFormatDto, ExportLayoutDto, ExportSummaryDto } from "./bindings";

export function chooseExportDestination(defaultPath: string, extension: string): Promise<string | null> {
  return save({ defaultPath, filters: [{ name: extension, extensions: [extension] }] });
}

export type {
  BackgroundProgressDto,
  BackgroundStatusDto,
  BackgroundTranslationProgressed,
  DraftTargetDto,
  HighlightColorDto,
  MatchSideDto,
  NoteDraftDto,
  NoteTargetDto,
  PlacementDto,
  SearchScopeDto,
  SnippetDto,
  TextSideDto,
} from "./bindings";
export type { NoteDto_Serialize as NoteDto, SearchHitDto_Serialize as SearchHitDto, SearchResultsDto_Serialize as SearchResultsDto } from "./bindings";
