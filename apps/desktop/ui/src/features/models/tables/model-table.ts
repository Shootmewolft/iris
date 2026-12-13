export const MODEL_TABLE = {
  DOWNLOADED: "downloaded",
  CATALOG: "catalog",
} as const;

export type ModelTableKind = (typeof MODEL_TABLE)[keyof typeof MODEL_TABLE];

export const CELL_CLASS = "border-b border-rule px-3 py-3.5 align-middle text-ui group-last:border-b-0";
export const HEADER_CELL_CLASS = "border-b-(length:--control-border) border-ink px-3 py-3.5 text-start text-label font-semibold";
