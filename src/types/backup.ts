// Cermin dari src-tauri/src/models/backup.rs — ubah keduanya bersamaan.

export interface BackupFile {
  fileName: string;
  sizeBytes: number;
}

export interface LastRestore {
  sourceFile: string;
  /** Timestamp UTC. */
  restoredAt: string;
}

export interface BackupOverview {
  backupDir: string;
  files: BackupFile[];
  lastRestore: LastRestore | null;
  pendingRestoreFailed: boolean;
}

export interface BackupResult {
  path: string;
  sizeBytes: number;
}

export interface RestorePreview {
  fileName: string;
  schemaVersion: number;
  materials: number;
  orders: number;
  rolls: number;
  latestOrderAt: string | null;
  currentOrders: number;
}
