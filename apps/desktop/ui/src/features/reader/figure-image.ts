export const FIGURE_STATUS = {
  WAITING: "waiting",
  LOADING: "loading",
  READY: "ready",
  UNAVAILABLE: "unavailable",
} as const;

export type FigureStatus = (typeof FIGURE_STATUS)[keyof typeof FIGURE_STATUS];

export interface FigureImage {
  readonly dataUrl: string;
  readonly widthPx: number;
  readonly heightPx: number;
}

export type FigureLoader = (paragraphId: string, widthPx: number) => Promise<FigureImage | undefined>;
