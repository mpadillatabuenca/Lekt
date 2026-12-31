export interface BackupResult {
  destDir: string;
  filesCopied: number;
  csvPath: string;
  timestamp: string;
}

export interface DbBackupItem {
  name: string;
  path: string;
  sizeBytes: number;
  createdAt: string;
}
