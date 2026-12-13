export const UPDATE_PHASE = {
  IDLE: "idle",
  CHECKING: "checking",
  UP_TO_DATE: "upToDate",
  AVAILABLE: "available",
  INSTALLING: "installing",
  READY: "ready",
  FAILED: "failed",
} as const;

export const DOWNLOAD_EVENT = {
  STARTED: "started",
  PROGRESS: "progress",
  FINISHED: "finished",
} as const;

export type DownloadEvent =
  | { readonly kind: typeof DOWNLOAD_EVENT.STARTED; readonly total: number | undefined }
  | { readonly kind: typeof DOWNLOAD_EVENT.PROGRESS; readonly bytes: number }
  | { readonly kind: typeof DOWNLOAD_EVENT.FINISHED };

export interface AvailableUpdate {
  readonly version: string;
  downloadAndInstall(onProgress: (event: DownloadEvent) => void): Promise<void>;
}

export type UpdatePhase =
  | { readonly kind: typeof UPDATE_PHASE.IDLE }
  | { readonly kind: typeof UPDATE_PHASE.CHECKING }
  | { readonly kind: typeof UPDATE_PHASE.UP_TO_DATE }
  | { readonly kind: typeof UPDATE_PHASE.AVAILABLE; readonly version: string }
  | { readonly kind: typeof UPDATE_PHASE.INSTALLING; readonly fraction: number }
  | { readonly kind: typeof UPDATE_PHASE.READY }
  | { readonly kind: typeof UPDATE_PHASE.FAILED };

export interface UpdateServices {
  check(): Promise<AvailableUpdate | null>;
  relaunch(): Promise<void> | void;
}

export class UpdateState {
  phase = $state<UpdatePhase>({ kind: UPDATE_PHASE.IDLE });
  #update: AvailableUpdate | null = null;
  readonly #services: UpdateServices;

  constructor(services: UpdateServices) {
    this.#services = services;
  }

  async check(): Promise<void> {
    this.phase = { kind: UPDATE_PHASE.CHECKING };
    try {
      this.#update = await this.#services.check();
      this.phase = this.#update
        ? { kind: UPDATE_PHASE.AVAILABLE, version: this.#update.version }
        : { kind: UPDATE_PHASE.UP_TO_DATE };
    } catch {
      this.phase = { kind: UPDATE_PHASE.FAILED };
    }
  }

  async install(onProgress: (fraction: number) => void = () => {}): Promise<void> {
    const update = this.#update;
    if (!update) return;
    let total = 0;
    let received = 0;
    this.phase = { kind: UPDATE_PHASE.INSTALLING, fraction: 0 };
    try {
      await update.downloadAndInstall((event) => {
        if (event.kind === DOWNLOAD_EVENT.STARTED) {
          total = event.total ?? 0;
        } else if (event.kind === DOWNLOAD_EVENT.PROGRESS && total > 0) {
          received += event.bytes;
          const fraction = Math.min(received / total, 1);
          this.phase = { kind: UPDATE_PHASE.INSTALLING, fraction };
          onProgress(fraction);
        }
      });
      this.phase = { kind: UPDATE_PHASE.READY };
      await this.#services.relaunch();
    } catch {
      this.phase = { kind: UPDATE_PHASE.FAILED };
    }
  }
}
