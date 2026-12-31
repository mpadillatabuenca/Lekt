import { useCallback, useEffect, useState } from "react";
import { FolderOpen, RefreshCw } from "lucide-react";
import { extractErrorMessage } from "../../shared/lib/tauri";
import { formatBytes, formatShortDate } from "../../shared/lib/format";
import type { Toast } from "../../shared/types/common";
import type { LibraryResponse } from "../library/types";
import { systemApi } from "../system/api";
import { backupApi } from "./api";
import type { DbBackupItem } from "./types";

interface BackupPageProps {
  library: LibraryResponse | null;
  busy: boolean;
  setBusy: (v: boolean) => void;
  refreshLibrary: () => Promise<void>;
  notify: (level: Toast["level"], message: string) => void;
}

export function BackupPage({
  library,
  busy,
  setBusy,
  refreshLibrary,
  notify,
}: BackupPageProps) {
  const [backups, setBackups] = useState<DbBackupItem[]>([]);
  const [koboBackupsDir, setKoboBackupsDir] = useState<string>("");

  const loadBackups = useCallback(async () => {
    try {
      const [list, dir] = await Promise.all([
        backupApi.listKoboDbBackups(),
        backupApi.getKoboDbBackupsDir(),
      ]);
      setBackups(list);
      setKoboBackupsDir(dir);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    }
  }, [notify]);

  useEffect(() => {
    void loadBackups();
  }, [loadBackups]);

  const runBackupTo = async (dir: string) => {
    setBusy(true);
    try {
      const res = await backupApi.backupLibrary(dir);
      await refreshLibrary();
      notify("ok", `Backed up ${res.filesCopied} files to ${res.destDir}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleChooseAndBackup = async () => {
    setBusy(true);
    try {
      const dir = await systemApi.pickFolder(
        "Select backup destination folder",
        library?.lastBackupDir ?? undefined,
      );
      if (!dir) return;
      const res = await backupApi.backupLibrary(dir);
      await refreshLibrary();
      notify("ok", `Backed up ${res.filesCopied} files to ${res.destDir}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleExportCsv = async () => {
    setBusy(true);
    try {
      const dir = await systemApi.pickFolder("Select folder for catalog CSV export");
      if (!dir) return;
      await backupApi.exportCatalogCsv(dir);
      notify("ok", "Catalog CSV exported");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenFolder = async (path: string) => {
    if (!path) return;
    try {
      await systemApi.openFolder(path);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    }
  };

  return (
    <div className="flex h-full w-full items-start justify-center overflow-y-auto bg-[var(--paper)] p-8">
      <div className="flex w-full max-w-2xl flex-col gap-5">
        <section className="border border-[var(--line-soft)] bg-[var(--surface)]">
          <div className="border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-5 py-2.5 text-[13px] font-semibold">
            Library Backup
          </div>
          <p className="border-b border-[var(--line-soft)] px-5 py-3 text-[12px] text-[var(--ink-2)]">
            Mirrors your active profile&apos;s EPUBs, covers, and catalog database to any folder
            (Google Drive, OneDrive, or external drive) and exports{" "}
            <span className="mono text-[11px]">lekt_catalog.csv</span>.
          </p>

          <div className="divide-y divide-[var(--line-row)] border-b border-[var(--line-soft)]">
            <div className="flex items-center justify-between gap-3 px-5 py-2.5">
              <span className="w-32 shrink-0 text-[12px] text-[var(--ink-muted)]">
                Profile folder
              </span>
              <span
                className="mono min-w-0 flex-1 truncate text-[11px]"
                title={library?.libraryDir}
              >
                {library?.libraryDir ?? "—"}
              </span>
              {library?.libraryDir && (
                <button
                  type="button"
                  onClick={() => void handleOpenFolder(library.libraryDir)}
                  className="inline-flex h-7 shrink-0 items-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] hover:border-[var(--line)] cursor-pointer"
                >
                  <FolderOpen className="h-3 w-3" />
                  Open folder
                </button>
              )}
            </div>

            <div className="flex items-center justify-between gap-3 px-5 py-2.5">
              <span className="w-32 shrink-0 text-[12px] text-[var(--ink-muted)]">
                Destination
              </span>
              <span
                className="mono min-w-0 flex-1 truncate text-[11px]"
                title={library?.lastBackupDir ?? undefined}
              >
                {library?.lastBackupDir ?? "Not set yet"}
              </span>
              {library?.lastBackupDir && (
                <button
                  type="button"
                  onClick={() => void handleOpenFolder(library.lastBackupDir!)}
                  className="inline-flex h-7 shrink-0 items-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] hover:border-[var(--line)] cursor-pointer"
                >
                  <FolderOpen className="h-3 w-3" />
                  Open folder
                </button>
              )}
            </div>

            <div className="flex items-center gap-3 px-5 py-2.5">
              <span className="w-32 shrink-0 text-[12px] text-[var(--ink-muted)]">
                Last backup
              </span>
              <span className="mono tabular text-[11px] text-[var(--ink)]">
                {library?.lastBackupAt ? formatShortDate(library.lastBackupAt) : "Never"}
              </span>
            </div>
          </div>

          <div className="flex flex-wrap gap-2 px-5 py-4">
            {library?.lastBackupDir ? (
              <>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void runBackupTo(library.lastBackupDir!)}
                  className="h-8 border border-[var(--line)] bg-[var(--accent)] px-4 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
                >
                  Back up now
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleChooseAndBackup()}
                  className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-3.5 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
                >
                  Change folder...
                </button>
              </>
            ) : (
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleChooseAndBackup()}
                className="h-8 border border-[var(--line)] bg-[var(--accent)] px-4 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
              >
                Choose folder &amp; back up
              </button>
            )}

            <button
              type="button"
              disabled={busy}
              onClick={() => void handleExportCsv()}
              className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-3.5 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
            >
              Export catalog CSV
            </button>
          </div>
        </section>

        <section className="border border-[var(--line-soft)] bg-[var(--surface)]">
          <div className="flex items-center justify-between gap-2 border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-5 py-2.5">
            <span className="text-[13px] font-semibold">Kobo Database Backups</span>
            <div className="flex items-center gap-1.5">
              {koboBackupsDir && (
                <button
                  type="button"
                  onClick={() => void handleOpenFolder(koboBackupsDir)}
                  className="inline-flex h-7 items-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] hover:border-[var(--line)] cursor-pointer"
                >
                  <FolderOpen className="h-3 w-3" />
                  Open folder
                </button>
              )}
              <button
                type="button"
                onClick={() => void loadBackups()}
                aria-label="Refresh backups"
                title="Refresh backups"
                className="flex h-7 w-7 items-center justify-center border border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] hover:border-[var(--line)] hover:text-[var(--ink)] cursor-pointer"
              >
                <RefreshCw className="h-3 w-3" />
              </button>
            </div>
          </div>

          <p className="border-b border-[var(--line-soft)] px-5 py-3 text-[12px] text-[var(--ink-2)]">
            A safety copy of <span className="mono text-[11px]">KoboReader.sqlite</span> is saved
            automatically on this PC before every Kobo sync, progress restore, or repair.
          </p>

          {backups.length === 0 ? (
            <div className="px-5 py-6 text-center text-[12px] text-[var(--ink-muted)]">
              No Kobo database backups yet
            </div>
          ) : (
            <table className="w-full border-collapse text-left">
              <thead className="border-b border-[var(--line-soft)]">
                <tr>
                  <th className="px-5 py-2 text-[11px] font-medium text-[var(--ink-muted)]">
                    File
                  </th>
                  <th className="w-24 px-4 py-2 text-right text-[11px] font-medium text-[var(--ink-muted)]">
                    Size
                  </th>
                  <th className="w-36 px-5 py-2 text-right text-[11px] font-medium text-[var(--ink-muted)]">
                    Date
                  </th>
                </tr>
              </thead>
              <tbody>
                {backups.map((b) => (
                  <tr key={b.path} className="border-b border-[var(--line-row)] last:border-b-0">
                    <td className="mono px-5 py-2 text-[11px]" title={b.path}>
                      {b.name}
                    </td>
                    <td className="mono tabular px-4 py-2 text-right text-[11px] text-[var(--ink-2)]">
                      {formatBytes(b.sizeBytes)}
                    </td>
                    <td className="mono tabular px-5 py-2 text-right text-[11px] text-[var(--ink-muted)]">
                      {formatShortDate(b.createdAt)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      </div>
    </div>
  );
}
