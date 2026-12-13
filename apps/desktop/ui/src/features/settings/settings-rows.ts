export const SETTING_ROW = {
  UI_LANGUAGE: "uiLanguage",
  TARGET: "target",
  SOURCE: "source",
  THEME: "theme",
  TEXT_SIZE: "textSize",
  DATABASE: "database",
  MODELS_DIR: "modelsDir",
  IMAGE_CACHE: "imageCache",
  BACKUP: "backup",
  ORIGIN: "origin",
  ACCELERATION: "acceleration",
  GPU_LAYERS: "gpuLayers",
  PARAMETERS: "parameters",
  MEMORY: "memory",
  PACE: "pace",
  INSTRUCTIONS: "instructions",
  SKIP: "skip",
  OCR: "ocr",
  DEVELOPER: "developer",
  LAN: "lan",
  ABOUT: "about",
} as const;

export type SettingRow = (typeof SETTING_ROW)[keyof typeof SETTING_ROW];

export const IMAGE_CACHE_LIMIT = {
  FIVE_GB: "fiveGb",
  TWO_GB: "twoGb",
  UNLIMITED: "unlimited",
} as const;

export const SOURCE_AUTO = "auto";

export const ACCELERATION = {
  AUTO: "auto",
  GPU: "gpu",
  CUDA: "cuda",
  CPU: "cpu",
} as const;

export const SKIP_KIND = {
  CODE: "code",
  FORMULA: "formula",
  URLS: "urls",
  BIBLIOGRAPHY: "bibliography",
} as const;

export const PROMPT_PROFILE = {
  HY_MT: "hyMt",
  GENERIC: "generic",
} as const;

export const PROJECT_LINK = {
  REPOSITORY: "repository",
  ISSUES: "issues",
} as const;

export const DEFAULT_UNLOAD_MINUTES = 10;

export const GPU_LAYER_SLIDER_MAX = 100;
export const NO_ORIGIN = "";
export const TEMPERATURE_STEP = 0.1;
