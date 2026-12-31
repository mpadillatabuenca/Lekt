import { invokeCommand } from "../../shared/lib/tauri";
import type { BackupResult, DbBackupItem } from "./types";

export const backupApi = {
  exportCatalogCsv: (destDir: string) =>
    invokeCommand<string>("export_catalog_csv", { destDir }),
  backupLibrary: (destDir: string) =>
    invokeCommand<BackupResult>("backup_library", { destDir }),
  listKoboDbBackups: () => invokeCommand<DbBackupItem[]>("list_kobo_db_backups"),
  getKoboDbBackupsDir: () => invokeCommand<string>("get_kobo_db_backups_dir"),
};
