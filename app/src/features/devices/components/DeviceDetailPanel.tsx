import { Trash2, Unplug } from "lucide-react";
import { formatBytes } from "../../../shared/lib/format";
import type { DeviceInfo, DeviceOnlyBook } from "../types";

interface DeviceDetailPanelProps {
  device: DeviceInfo;
  busy: boolean;
  deviceOnlyBooks: DeviceOnlyBook[] | null;
  onSync: (dev: DeviceInfo) => void;
  onRestoreKobo: (dev: DeviceInfo) => void;
  onBackupDb: (dev: DeviceInfo) => void;
  onRepairDb: (dev: DeviceInfo) => void;
  onEject: (dev: DeviceInfo) => void;
  onRemove: (dev: DeviceInfo) => void;
  onScanDeviceOnly: (dev: DeviceInfo) => void;
  onImportDeviceBooks: (paths: string[], dev: DeviceInfo) => void;
}

export function DeviceDetailPanel({
  device,
  busy,
  deviceOnlyBooks,
  onSync,
  onRestoreKobo,
  onBackupDb,
  onRepairDb,
  onEject,
  onRemove,
  onScanDeviceOnly,
  onImportDeviceBooks,
}: DeviceDetailPanelProps) {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-5">
      <section className="border border-[var(--line-soft)] bg-[var(--surface)]">
        <div className="flex items-baseline justify-between gap-4 border-b border-[var(--line-row)] px-5 py-4">
          <div className="min-w-0">
            <h2 className="text-[15px] font-semibold">{device.name}</h2>
            <p className="mono mt-0.5 truncate text-[11px] text-[var(--ink-muted)]">
              {device.mountPath}
              {device.firmware ? ` · ${device.firmware}` : ""}
            </p>
          </div>
          {device.kind === "kobo" && device.koboHealth ? (
            <span
              className={`mono shrink-0 text-[11px] font-semibold ${
                device.koboHealth.integrityOk ? "text-[var(--ok)]" : "text-[var(--err)]"
              }`}
            >
              {device.koboHealth.integrityOk ? "SQLite OK" : "SQLite Error"}
            </span>
          ) : (
            <span
              className={`mono shrink-0 text-[11px] font-semibold ${
                device.connected ? "text-[var(--ok)]" : "text-[var(--ink-muted)]"
              }`}
            >
              {device.connected ? "Connected" : "Offline"}
            </span>
          )}
        </div>

        {device.totalBytes > 0 && (
          <div className="border-b border-[var(--line-soft)] px-5 py-4">
            <div className="mono tabular mb-2 flex justify-between text-[11px] text-[var(--ink-2)]">
              <span>Storage</span>
              <span>
                {formatBytes(Math.max(0, device.totalBytes - device.freeBytes))} /{" "}
                {formatBytes(device.totalBytes)}
              </span>
            </div>
            <div className="h-[4px] w-full bg-[var(--line-soft)]">
              <div
                className="h-full bg-[var(--ink)]"
                style={{
                  width: `${Math.min(
                    100,
                    Math.round(
                      (Math.max(0, device.totalBytes - device.freeBytes) / device.totalBytes) * 100,
                    ),
                  )}%`,
                }}
              />
            </div>
          </div>
        )}

        {device.kind === "kobo" && device.koboHealth ? (
          <div className="grid grid-cols-3 border-b border-[var(--line-soft)]">
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Sideloaded</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.koboHealth.sideloadedBooks}
              </div>
            </div>
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Collections</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.koboHealth.activeShelves}
              </div>
            </div>
            <div className="px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Page size</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.koboHealth.pageSize} B
              </div>
            </div>
          </div>
        ) : device.kind === "kindle" ? (
          <div className="grid grid-cols-3 border-b border-[var(--line-soft)]">
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Books</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.bookCount}
              </div>
            </div>
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Highlights</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.highlightCount}
              </div>
            </div>
            <div className="px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Format</div>
              <div className="mono mt-0.5 text-[15px] font-semibold">{device.format}</div>
            </div>
          </div>
        ) : (
          <div className="grid grid-cols-3 border-b border-[var(--line-soft)]">
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Books</div>
              <div className="mono tabular mt-0.5 text-[15px] font-semibold">
                {device.bookCount}
              </div>
            </div>
            <div className="border-r border-[var(--line-soft)] px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">Format</div>
              <div className="mono mt-0.5 text-[15px] font-semibold">{device.format}</div>
            </div>
            <div className="px-5 py-3">
              <div className="text-[11px] text-[var(--ink-muted)]">KOReader</div>
              <div className="mono mt-0.5 text-[15px] font-semibold">
                {device.hasKoreader ? "Yes" : "No"}
              </div>
            </div>
          </div>
        )}

        <div className="flex flex-wrap gap-2 px-5 py-4">
          {device.connected && (
            <button
              type="button"
              disabled={busy}
              onClick={() => onSync(device)}
              className="h-8 border border-[var(--line)] bg-[var(--accent)] px-4 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
            >
              Sync device
            </button>
          )}

          {device.connected && device.kind === "kobo" && (
            <>
              <button
                type="button"
                disabled={busy}
                onClick={() => onRestoreKobo(device)}
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-3.5 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Restore progress
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => onBackupDb(device)}
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-3.5 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Backup DB
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => onRepairDb(device)}
                className={`h-8 border px-3.5 text-[12px] font-medium cursor-pointer ${
                  device.koboHealth?.integrityOk === false
                    ? "border-[var(--warn)] bg-[var(--warn-bg)] text-[var(--warn)]"
                    : "border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] hover:border-[var(--line)] hover:text-[var(--ink)]"
                }`}
              >
                Repair DB
              </button>
            </>
          )}

          {device.connected && !device.saved && (
            <button
              type="button"
              disabled={busy}
              onClick={() => onEject(device)}
              className="ml-auto inline-flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-3 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
            >
              <Unplug className="h-3.5 w-3.5" />
              Eject safely
            </button>
          )}

          {device.saved && (
            <button
              type="button"
              disabled={busy}
              onClick={() => onRemove(device)}
              className="ml-auto inline-flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-3 text-[12px] text-[var(--err)] hover:border-[var(--err)] cursor-pointer"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Remove folder
            </button>
          )}
        </div>
      </section>

      {device.connected && (
        <section className="border border-[var(--line-soft)] bg-[var(--surface)]">
          <div className="flex items-center justify-between gap-2 border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-5 py-2.5">
            <span className="text-[12px] font-semibold">Books only on device</span>
            <div className="flex items-center gap-2">
              {deviceOnlyBooks && deviceOnlyBooks.length > 0 && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    onImportDeviceBooks(
                      deviceOnlyBooks.map((b) => b.path),
                      device,
                    )
                  }
                  className="btn-primary h-7 px-2.5 text-[11px] font-medium cursor-pointer"
                >
                  Import all ({deviceOnlyBooks.length})
                </button>
              )}
              <button
                type="button"
                disabled={busy}
                onClick={() => onScanDeviceOnly(device)}
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Scan device
              </button>
            </div>
          </div>

          {!deviceOnlyBooks ? (
            <div className="px-5 py-4 text-[12px] text-[var(--ink-muted)]">
              Find EPUB/KEPUB books on {device.name} that are missing from your active profile.
            </div>
          ) : deviceOnlyBooks.length === 0 ? (
            <div className="px-5 py-4 text-[12px] text-[var(--ink-muted)]">
              No missing books found on {device.name}.
            </div>
          ) : (
            <ul className="divide-y divide-[var(--line-row)]">
              {deviceOnlyBooks.map((b) => (
                <li key={b.path} className="flex items-center justify-between gap-3 px-5 py-2.5">
                  <div className="min-w-0">
                    <div className="truncate text-[12px] font-medium">{b.title}</div>
                    <div className="mono text-[10px] text-[var(--ink-muted)]">
                      {b.format} · {formatBytes(b.fileSize)}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => onImportDeviceBooks([b.path], device)}
                    className="h-7 shrink-0 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                  >
                    Import
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>
      )}
    </div>
  );
}
