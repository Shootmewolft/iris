import type { BlockRegionDto } from "../../shared/ipc";

export const PAGE_IMAGE_STATUS = {
  LOADING: "loading",
  READY: "ready",
  FAILED: "failed",
} as const;

export type PageImageStatus = (typeof PAGE_IMAGE_STATUS)[keyof typeof PAGE_IMAGE_STATUS];

export interface PageRegion {
  readonly paragraphId: string;
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

export function toPageRegion({ blockId, x, y, width, height }: BlockRegionDto): PageRegion[] {
  if (x === null || y === null || width === null || height === null) {
    return [];
  }
  return [{ paragraphId: String(blockId), x, y, width, height }];
}

export type PageImage =
  | { readonly status: typeof PAGE_IMAGE_STATUS.LOADING }
  | { readonly status: typeof PAGE_IMAGE_STATUS.FAILED }
  | {
      readonly status: typeof PAGE_IMAGE_STATUS.READY;
      readonly dataUrl: string;
      readonly widthPx: number;
      readonly heightPx: number;
      readonly regions: readonly PageRegion[];
    };

export const RENDER_WIDTH_STEP_PX = 256;
export const MAX_CACHED_PAGE_IMAGES = 24;
const MIN_BUCKETS = 1;
const KEY_SEPARATOR = ":";

export function renderWidthFor(cssWidth: number, pixelRatio: number): number {
  const buckets = Math.max(MIN_BUCKETS, Math.ceil((cssWidth * pixelRatio) / RENDER_WIDTH_STEP_PX));
  return buckets * RENDER_WIDTH_STEP_PX;
}

export function pageImageKey(documentId: number, section: number, widthPx: number): string {
  return [documentId, section, widthPx].join(KEY_SEPARATOR);
}
