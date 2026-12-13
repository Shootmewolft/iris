import { describe, expect, it, vi } from "vitest";
import { DOWNLOAD_EVENT, UPDATE_PHASE, UpdateState, type AvailableUpdate } from "./updates.svelte";

function availableUpdate(chunks: readonly number[], total: number): AvailableUpdate {
  return {
    version: "0.2.0",
    downloadAndInstall: async (onProgress) => {
      onProgress({ kind: DOWNLOAD_EVENT.STARTED, total });
      for (const chunk of chunks) onProgress({ kind: DOWNLOAD_EVENT.PROGRESS, bytes: chunk });
      onProgress({ kind: DOWNLOAD_EVENT.FINISHED });
    },
  };
}

describe("UpdateState", () => {
  it("reports that the app is up to date", async () => {
    const state = new UpdateState({ check: async () => null, relaunch: vi.fn() });
    await state.check();
    expect(state.phase).toEqual({ kind: UPDATE_PHASE.UP_TO_DATE });
  });

  it("offers an available update with its version", async () => {
    const state = new UpdateState({ check: async () => availableUpdate([], 10), relaunch: vi.fn() });
    await state.check();
    expect(state.phase).toEqual({ kind: UPDATE_PHASE.AVAILABLE, version: "0.2.0" });
  });

  it("installs with progress and relaunches", async () => {
    const relaunch = vi.fn();
    const seen: number[] = [];
    const state = new UpdateState({ check: async () => availableUpdate([4, 6], 10), relaunch });
    await state.check();
    await state.install((fraction) => seen.push(fraction));
    expect(seen).toEqual([0.4, 1]);
    expect(state.phase).toEqual({ kind: UPDATE_PHASE.READY });
    expect(relaunch).toHaveBeenCalledOnce();
  });

  it("shows a failure when checking fails", async () => {
    const state = new UpdateState({
      check: async () => {
        throw new Error("offline");
      },
      relaunch: vi.fn(),
    });
    await state.check();
    expect(state.phase).toEqual({ kind: UPDATE_PHASE.FAILED });
  });
});
