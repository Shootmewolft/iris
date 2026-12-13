import { m } from "../../shared/i18n";
import type { BackgroundProgressDto, BackgroundStatusDto } from "../../shared/ipc";

export const BACKGROUND_STATUS = {
  RUNNING: "running",
  PAUSED: "paused",
  COMPLETED: "completed",
} as const satisfies Record<string, BackgroundStatusDto>;

export type BackgroundStatus = (typeof BACKGROUND_STATUS)[keyof typeof BACKGROUND_STATUS];

export interface BackgroundView {
  readonly status: BackgroundStatus;
  readonly translated: number;
  readonly total: number;
}

export const BACKGROUND_STATUS_LABEL: Record<BackgroundStatus, () => string> = {
  [BACKGROUND_STATUS.RUNNING]: () => m["background.status.running"](),
  [BACKGROUND_STATUS.PAUSED]: () => m["background.status.paused"](),
  [BACKGROUND_STATUS.COMPLETED]: () => m["background.status.completed"](),
};

const FULL = 1;
const EMPTY = 0;

export function toBackgroundView(progress: BackgroundProgressDto): BackgroundView {
  return { status: progress.status, translated: progress.translated, total: progress.total };
}

export function completedFraction(view: BackgroundView): number {
  return view.total === EMPTY ? EMPTY : Math.min(FULL, view.translated / view.total);
}

export function backgroundLabel(view: BackgroundView): string {
  return m["background.progress"]({ translated: view.translated, total: view.total });
}
