// Cermin dari src-tauri/src/models/system.rs — ubah keduanya bersamaan.

export interface DatabaseStatus {
  path: string;
  sqliteVersion: string;
  journalMode: string;
  foreignKeys: boolean;
  schemaVersion: number;
}

export interface SystemStatus {
  appVersion: string;
  database: DatabaseStatus;
}
