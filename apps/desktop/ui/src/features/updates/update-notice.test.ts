import { describe, expect, it, vi } from "vitest";
import { UPDATE_NOTICE, UpdateNoticeState, installsWhenPostponed, releaseNotes, type OfferedUpdate } from "./update-notice.svelte";

function offered(
  install: () => Promise<void> = async () => {},
  installLater: () => Promise<void> = install,
): OfferedUpdate {
  return { version: "0.4.0", notes: ["Exportación a EPUB"], install, installLater };
}

describe("installsWhenPostponed", () => {
  it("installs in the background where the installer does not quit the app", () => {
    expect(installsWhenPostponed("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15")).toBe(true);
    expect(installsWhenPostponed("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15")).toBe(true);
  });

  it("waits for the next launch on Windows, where installing quits the app", () => {
    expect(installsWhenPostponed("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/120.0")).toBe(false);
  });
});

describe("releaseNotes", () => {
  it("turns the release body into one note per line without list marks", () => {
    expect(releaseNotes("- Exportación a EPUB\n* Glosario global\n\n  • OCR más rápido  \n")).toEqual([
      "Exportación a EPUB",
      "Glosario global",
      "OCR más rápido",
    ]);
  });

  it("has no notes without a body", () => {
    expect(releaseNotes(undefined)).toEqual([]);
  });
});

describe("UpdateNoticeState", () => {
  it("stays hidden when there is no update", async () => {
    const state = new UpdateNoticeState({ check: async () => null, relaunch: vi.fn() });

    await state.check();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.HIDDEN });
  });

  it("offers a found update with its version and notes", async () => {
    const state = new UpdateNoticeState({ check: async () => offered(), relaunch: vi.fn() });

    await state.check();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.OFFERED, version: "0.4.0", notes: ["Exportación a EPUB"] });
  });

  it("stays hidden when checking fails", async () => {
    const state = new UpdateNoticeState({
      check: async () => {
        throw new Error("offline");
      },
      relaunch: vi.fn(),
    });

    await state.check();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.HIDDEN });
  });

  it("installs and relaunches when restarting now", async () => {
    const install = vi.fn(async () => {});
    const relaunch = vi.fn();
    const state = new UpdateNoticeState({ check: async () => offered(install), relaunch });
    await state.check();

    await state.restartNow();

    expect(install).toHaveBeenCalledOnce();
    expect(relaunch).toHaveBeenCalledOnce();
  });

  it("installs and relaunches at launch an update postponed last time", async () => {
    const install = vi.fn(async () => {});
    const relaunch = vi.fn();
    const state = new UpdateNoticeState({
      check: async () => ({ ...offered(install), postponedBefore: true }),
      relaunch,
    });

    await state.check();

    expect(install).toHaveBeenCalledOnce();
    expect(relaunch).toHaveBeenCalledOnce();
  });

  it("offers the update again when installing a postponed one at launch fails", async () => {
    const install = vi.fn(async () => {
      throw new Error("offline");
    });
    const state = new UpdateNoticeState({
      check: async () => ({ ...offered(install), postponedBefore: true }),
      relaunch: vi.fn(),
    });

    await state.check();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.FAILED, version: "0.4.0", notes: ["Exportación a EPUB"] });
  });

  it("uses the postponed install without relaunching and hides the card", async () => {
    const install = vi.fn(async () => {});
    const installLater = vi.fn(async () => {});
    const relaunch = vi.fn();
    const state = new UpdateNoticeState({ check: async () => offered(install, installLater), relaunch });
    await state.check();

    await state.later();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.HIDDEN });
    expect(installLater).toHaveBeenCalledOnce();
    expect(install).not.toHaveBeenCalled();
    expect(relaunch).not.toHaveBeenCalled();
  });

  it("keeps the card with a failure when installing now fails", async () => {
    const relaunch = vi.fn();
    const state = new UpdateNoticeState({
      check: async () =>
        offered(async () => {
          throw new Error("signature");
        }),
      relaunch,
    });
    await state.check();

    await state.restartNow();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.FAILED, version: "0.4.0", notes: ["Exportación a EPUB"] });
    expect(relaunch).not.toHaveBeenCalled();
  });

  it("only hides the card after a failed installation is postponed", async () => {
    const install = vi.fn(async () => {
      throw new Error("signature");
    });
    const state = new UpdateNoticeState({ check: async () => offered(install), relaunch: vi.fn() });
    await state.check();
    await state.restartNow();

    await state.later();

    expect(state.phase).toEqual({ kind: UPDATE_NOTICE.HIDDEN });
    expect(install).toHaveBeenCalledOnce();
  });
});
