import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import BackupView from "./BackupView.svelte";
import { BACKUP_STATUS } from "./backup";

describe("BackupView", () => {
  it("creates and restores backups", async () => {
    const user = userEvent.setup();
    const onCreate = vi.fn();
    const onRestore = vi.fn();
    render(BackupView, { status: BACKUP_STATUS.IDLE, onCreate, onRestore });

    await user.click(screen.getByRole("button", { name: m["backup.create"]() }));
    await user.click(screen.getByRole("button", { name: m["backup.restore"]() }));

    expect(onCreate).toHaveBeenCalledOnce();
    expect(onRestore).toHaveBeenCalledOnce();
  });

  it("explains a rejected file and blocks buttons while restoring", () => {
    const { rerender } = render(BackupView, { status: BACKUP_STATUS.NOT_A_BACKUP, onCreate: vi.fn(), onRestore: vi.fn() });
    expect(screen.getByRole("status")).toHaveTextContent(m["backup.error.notABackup"]());

    rerender({ status: BACKUP_STATUS.RESTORING, onCreate: vi.fn(), onRestore: vi.fn() });
    expect(screen.getByRole("button", { name: m["backup.restore"]() })).toBeDisabled();
  });
});
