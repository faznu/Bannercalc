import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  backupDatabase,
  backupOverview,
  cancelRestore,
  commitRestore,
  stageRestore,
} from "./backup";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/backup", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue(null);
  });

  it("memanggil command Rust tanpa mengirim path file dari frontend", async () => {
    await backupOverview();
    await backupDatabase();
    await stageRestore();
    await cancelRestore();
    await commitRestore();

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["backup_overview", undefined],
      ["backup_database", undefined],
      ["stage_restore", undefined],
      ["cancel_restore", undefined],
      ["commit_restore", undefined],
    ]);
  });
});
