import type { BackupOverview, BackupResult, RestorePreview } from "../types/backup";
import { call } from "./tauri";

export const backupOverview = () => call<BackupOverview>("backup_overview");

/** Membuka dialog "Simpan sebagai" di Rust. `null` bila dibatalkan. */
export const backupDatabase = () => call<BackupResult | null>("backup_database");

/** Membuka dialog pilih file di Rust, lalu memvalidasi backup. `null` bila dibatalkan. */
export const stageRestore = () => call<RestorePreview | null>("stage_restore");

export const cancelRestore = () => call<void>("cancel_restore");

/** Menyimpan salinan pengaman lalu membuka ulang aplikasi. Hasil: lokasi salinan pengaman. */
export const commitRestore = () => call<string>("commit_restore");
