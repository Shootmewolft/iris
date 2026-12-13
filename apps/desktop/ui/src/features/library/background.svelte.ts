import type { UnlistenFn } from "@tauri-apps/api/event";
import { SvelteMap } from "svelte/reactivity";
import { commands, events, type BackgroundProgressDto } from "../../shared/ipc";
import { toBackgroundView, type BackgroundView } from "./background";

export class BackgroundTracker {
  readonly progress = new SvelteMap<number, BackgroundView>();
  #unlisten: UnlistenFn | undefined;

  async load(): Promise<void> {
    try {
      (await commands.backgroundList()).forEach((progress) => this.#store(progress));
    } catch {
      return;
    }
  }

  async loadDocument(documentId: number): Promise<void> {
    try {
      const progress = await commands.backgroundProgress(documentId);
      if (progress) {
        this.#store(progress);
      }
    } catch {
      return;
    }
  }

  async listen(): Promise<void> {
    this.#unlisten = await events.backgroundTranslationProgressed.listen(({ payload }) => this.#store(payload));
  }

  stop(): void {
    this.#unlisten?.();
    this.#unlisten = undefined;
  }

  async start(documentId: number): Promise<void> {
    try {
      this.#store(await commands.backgroundStart(documentId));
    } catch {
      return;
    }
  }

  async pause(documentId: number): Promise<void> {
    try {
      this.#store(await commands.backgroundPause(documentId));
    } catch {
      return;
    }
  }

  #store(progress: BackgroundProgressDto): void {
    this.progress.set(progress.documentId, toBackgroundView(progress));
  }
}
