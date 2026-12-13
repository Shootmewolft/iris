export const UPDATE_NOTICE = {
  HIDDEN: "hidden",
  OFFERED: "offered",
  INSTALLING: "installing",
  FAILED: "failed",
} as const;

export interface OfferedUpdate {
  readonly version: string;
  readonly notes: readonly string[];
  readonly postponedBefore?: boolean;
  install(): Promise<void>;
  installLater(): Promise<void>;
}

export interface UpdateNoticeServices {
  check(): Promise<OfferedUpdate | null>;
  relaunch(): Promise<void> | void;
}

interface ShownUpdate {
  readonly version: string;
  readonly notes: readonly string[];
}

export type UpdateNoticePhase =
  | { readonly kind: typeof UPDATE_NOTICE.HIDDEN }
  | ({ readonly kind: typeof UPDATE_NOTICE.OFFERED } & ShownUpdate)
  | ({ readonly kind: typeof UPDATE_NOTICE.INSTALLING } & ShownUpdate)
  | ({ readonly kind: typeof UPDATE_NOTICE.FAILED } & ShownUpdate);

const INSTALLER_QUITS_APP_PATTERN = /Windows/;

export function installsWhenPostponed(userAgent: string): boolean {
  return !INSTALLER_QUITS_APP_PATTERN.test(userAgent);
}

const LIST_MARK_PATTERN = /^\s*(?:[-*•]|\d+[.)])\s+/;
const LINE_BREAK_PATTERN = /\r?\n/;

export function releaseNotes(body: string | undefined): string[] {
  return (body ?? "")
    .split(LINE_BREAK_PATTERN)
    .map((line) => line.replace(LIST_MARK_PATTERN, "").trim())
    .filter((line) => line !== "");
}

export class UpdateNoticeState {
  phase = $state<UpdateNoticePhase>({ kind: UPDATE_NOTICE.HIDDEN });
  #update: OfferedUpdate | null = null;
  readonly #services: UpdateNoticeServices;

  constructor(services: UpdateNoticeServices) {
    this.#services = services;
  }

  async check(): Promise<void> {
    try {
      this.#update = await this.#services.check();
    } catch {
      this.#update = null;
    }
    this.phase = this.#update ? this.#shown(UPDATE_NOTICE.OFFERED, this.#update) : { kind: UPDATE_NOTICE.HIDDEN };
    if (this.#update?.postponedBefore) {
      await this.restartNow();
    }
  }

  async restartNow(): Promise<void> {
    const update = this.#update;
    if (!update) return;
    this.phase = this.#shown(UPDATE_NOTICE.INSTALLING, update);
    try {
      await update.install();
    } catch {
      this.phase = this.#shown(UPDATE_NOTICE.FAILED, update);
      return;
    }
    await this.#services.relaunch();
  }

  async later(): Promise<void> {
    const update = this.phase.kind === UPDATE_NOTICE.FAILED ? null : this.#update;
    this.phase = { kind: UPDATE_NOTICE.HIDDEN };
    if (!update) return;
    try {
      await update.installLater();
    } catch {
      this.#update = null;
    }
  }

  #shown<Kind extends typeof UPDATE_NOTICE.OFFERED | typeof UPDATE_NOTICE.INSTALLING | typeof UPDATE_NOTICE.FAILED>(
    kind: Kind,
    update: OfferedUpdate,
  ): { readonly kind: Kind } & ShownUpdate {
    return { kind, version: update.version, notes: update.notes };
  }
}
