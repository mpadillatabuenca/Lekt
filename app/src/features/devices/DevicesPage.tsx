import { useEffect, useState } from "react";
import { FolderPlus, RefreshCw, Wifi } from "lucide-react";
import { ResizeHandle } from "../../shared/components/ui/ResizeHandle";
import { useResizableWidth } from "../../shared/hooks/useResizable";
import { DEFAULT_PANE_WIDTHS, PANE_BOUNDS } from "../../shared/lib/layout";
import { extractErrorMessage } from "../../shared/lib/tauri";
import type { Toast } from "../../shared/types/common";
import { systemApi } from "../system/api";
import { devicesApi } from "./api";
import { DeviceDetailPanel } from "./components/DeviceDetailPanel";
import { WifiSyncPanel } from "./components/WifiSyncPanel";
import {
  DEVICE_KIND_LABELS,
  type DeviceInfo,
  type DeviceKind,
  type DeviceOnlyBook,
  type WifiServerStatus,
} from "./types";

interface DevicesPageProps {
  devices: DeviceInfo[];
  wifiStatus: WifiServerStatus | null;
  busy: boolean;
  setBusy: (v: boolean) => void;
  refreshLibrary: () => Promise<void>;
  refreshDevices: (silent?: boolean) => Promise<void>;
  setWifiStatus: (s: WifiServerStatus) => void;
  refreshWifi: () => Promise<void>;
  notify: (level: Toast["level"], message: string) => void;
}

const WIFI_SELECTION = "__wifi__";

export function DevicesPage({
  devices,
  wifiStatus,
  busy,
  setBusy,
  refreshLibrary,
  refreshDevices,
  setWifiStatus,
  refreshWifi,
  notify,
}: DevicesPageProps) {
  const [selectedKey, setSelectedKey] = useState<string>(devices[0]?.id ?? WIFI_SELECTION);
  const [addingFolder, setAddingFolder] = useState(false);
  const [newName, setNewName] = useState("");
  const [newKind, setNewKind] = useState<DeviceKind>("folder");
  const [portInput, setPortInput] = useState(String(wifiStatus?.port ?? 8787));
  const [deviceOnlyBooks, setDeviceOnlyBooks] = useState<DeviceOnlyBook[] | null>(null);
  const devicesPane = useResizableWidth(
    "lekt-pane-devices",
    DEFAULT_PANE_WIDTHS.devices,
    PANE_BOUNDS.devices,
  );

  useEffect(() => {
    if (selectedKey !== WIFI_SELECTION && !devices.some((d) => d.id === selectedKey)) {
      setSelectedKey(devices[0]?.id ?? WIFI_SELECTION);
    }
  }, [devices, selectedKey]);

  useEffect(() => {
    setDeviceOnlyBooks(null);
  }, [selectedKey]);

  useEffect(() => {
    if (wifiStatus?.port) {
      setPortInput(String(wifiStatus.port));
    }
  }, [wifiStatus?.port]);

  const selectedDevice =
    selectedKey === WIFI_SELECTION ? null : devices.find((d) => d.id === selectedKey) ?? null;

  const handleAddFolder = async () => {
    const cleanName = newName.trim();
    if (!cleanName) {
      notify("warn", "Enter a device name");
      return;
    }
    setBusy(true);
    try {
      const folder = await systemApi.pickFolder("Select device folder");
      if (!folder) return;
      const list = await devicesApi.addSavedDevice(cleanName, newKind, folder);
      await refreshDevices(true);
      const added = list.find((d) => d.mountPath === folder);
      if (added) setSelectedKey(added.id);
      setAddingFolder(false);
      setNewName("");
      notify("ok", `Added "${cleanName}"`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRemoveDevice = async (dev: DeviceInfo) => {
    setBusy(true);
    try {
      await devicesApi.removeSavedDevice(dev.id);
      await refreshDevices(true);
      notify("ok", `Removed "${dev.name}"`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleEject = async (dev: DeviceInfo) => {
    if (!window.confirm(`Safely eject ${dev.name} (${dev.mountPath})?`)) return;
    setBusy(true);
    try {
      await devicesApi.ejectDevice(dev.mountPath);
      await refreshDevices(true);
      notify("ok", `${dev.name} safely ejected`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleScanDeviceOnly = async (dev: DeviceInfo) => {
    setBusy(true);
    try {
      const found = await devicesApi.scanDeviceOnlyBooks(dev.kind, dev.mountPath);
      setDeviceOnlyBooks(found);
      if (found.length === 0) {
        notify("info", "All books on this device are already in Lekt");
      }
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleImportDeviceBooks = async (paths: string[], dev: DeviceInfo) => {
    setBusy(true);
    try {
      const res = await devicesApi.importBooksFromDevice(paths);
      await refreshLibrary();
      const remaining = await devicesApi.scanDeviceOnlyBooks(dev.kind, dev.mountPath);
      setDeviceOnlyBooks(remaining);
      notify(
        res.errors.length > 0 ? "warn" : "ok",
        `Imported ${res.imported} book${res.imported === 1 ? "" : "s"} from ${dev.name}`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSync = async (dev: DeviceInfo) => {
    setBusy(true);
    try {
      const res = await devicesApi.syncDevice(dev.id, dev.kind, dev.mountPath);
      await Promise.all([refreshLibrary(), refreshDevices(true)]);
      notify(
        res.warnings.length > 0 ? "warn" : "ok",
        `${dev.name}: ${res.sentBooks} sent, ${res.pulledProgress} updated`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRestoreKobo = async (dev: DeviceInfo) => {
    const ok = window.confirm("Restore reading progress (%) from this profile to Kobo?");
    if (!ok) return;
    setBusy(true);
    try {
      const res = await devicesApi.restoreProgressToKobo(dev.mountPath);
      await refreshDevices(true);
      notify("ok", `Restored ${res.restoredBooks} books`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBackupDb = async (dev: DeviceInfo) => {
    setBusy(true);
    try {
      await devicesApi.backupKoboDb(dev.mountPath);
      await refreshDevices(true);
      notify("ok", "KoboReader.sqlite backed up");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRepairDb = async (dev: DeviceInfo) => {
    const ok = window.confirm("Rebuild KoboReader.sqlite (page_size=1024)?");
    if (!ok) return;
    setBusy(true);
    try {
      const res = await devicesApi.repairKoboDb(dev.mountPath);
      await refreshDevices(true);
      notify(res.integrityOk ? "ok" : "warn", res.integrityOk ? "SQLite repaired" : res.message);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleToggleWifi = async () => {
    setBusy(true);
    try {
      if (wifiStatus?.running) {
        const st = await devicesApi.stopWifiServer();
        setWifiStatus(st);
        notify("info", "Wi-Fi Sync stopped");
      } else {
        const parsed = Number.parseInt(portInput, 10);
        const port = Number.isFinite(parsed) && parsed > 0 && parsed < 65536 ? parsed : 8787;
        const st = await devicesApi.startWifiServer(port);
        setWifiStatus(st);
        notify("ok", `Wi-Fi Sync running on :${st.port}`);
      }
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const copyText = async (value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      notify("ok", "Copied");
    } catch {
      notify("warn", value);
    }
  };

  return (
    <div className="flex h-full w-full overflow-hidden">
      <aside
        style={{ width: devicesPane.width }}
        className="flex shrink-0 flex-col bg-[var(--surface-alt)]"
      >
        <div className="flex-1 overflow-y-auto">
          {devices.length === 0 ? (
            <div className="px-3.5 py-4 text-[12px] text-[var(--ink-muted)]">No devices</div>
          ) : (
            devices.map((dev) => {
              const active = selectedKey === dev.id;
              return (
                <button
                  key={dev.id}
                  type="button"
                  onClick={() => setSelectedKey(dev.id)}
                  className={`flex w-full items-center justify-between gap-2 border-b border-[var(--line-row)] px-3.5 py-2.5 text-left cursor-pointer ${
                    active ? "bg-[var(--paper)]" : "hover:bg-[var(--surface)]"
                  }`}
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className={`h-1.5 w-1.5 shrink-0 ${
                        dev.connected
                          ? dev.koboHealth && !dev.koboHealth.integrityOk
                            ? "bg-[var(--err)]"
                            : "bg-[var(--ok)]"
                          : "bg-[var(--line-soft)]"
                      }`}
                    />
                    <span className="truncate text-[12px] font-medium">{dev.name}</span>
                  </div>
                  <span className="shrink-0 text-[10px] text-[var(--ink-muted)]">
                    {DEVICE_KIND_LABELS[dev.kind]}
                  </span>
                </button>
              );
            })
          )}

          <div className="border-t border-[var(--line-soft)]">
            <button
              type="button"
              onClick={() => {
                setSelectedKey(WIFI_SELECTION);
                void refreshWifi();
              }}
              className={`flex w-full items-center justify-between gap-2 border-b border-[var(--line-row)] px-3.5 py-2.5 text-left cursor-pointer ${
                selectedKey === WIFI_SELECTION ? "bg-[var(--paper)]" : "hover:bg-[var(--surface)]"
              }`}
            >
              <div className="flex items-center gap-2">
                <span
                  className={`h-1.5 w-1.5 shrink-0 ${
                    wifiStatus?.running ? "bg-[var(--ok)]" : "bg-[var(--line-soft)]"
                  }`}
                />
                <Wifi className="h-3 w-3 text-[var(--ink-2)]" />
                <span className="text-[12px] font-medium">Wi-Fi Sync</span>
              </div>
            </button>
          </div>
        </div>

        {addingFolder && (
          <div className="flex flex-col gap-1.5 border-t border-[var(--line-soft)] bg-[var(--surface)] p-2.5">
            <input
              type="text"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="Name"
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px]"
            />
            <select
              aria-label="Device kind"
              value={newKind}
              onChange={(e) => setNewKind(e.target.value as DeviceKind)}
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px]"
            >
              <option value="folder">Folder</option>
              <option value="kindle">Kindle</option>
              <option value="pocketbook">PocketBook</option>
              <option value="android">Android</option>
              <option value="koreader">KOReader</option>
              <option value="kobo">Kobo</option>
            </select>
            <div className="flex gap-1.5">
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleAddFolder()}
                className="btn-primary h-7 flex-1 text-[11px] font-medium cursor-pointer"
              >
                Pick folder
              </button>
              <button
                type="button"
                onClick={() => {
                  setAddingFolder(false);
                  setNewName("");
                }}
                className="h-7 border border-[var(--line-soft)] px-2 text-[11px] cursor-pointer"
              >
                Cancel
              </button>
            </div>
          </div>
        )}

        <div className="grid grid-cols-2 border-t border-[var(--line-soft)] bg-[var(--surface)]">
          <button
            type="button"
            disabled={busy}
            onClick={() => void refreshDevices(false)}
            className="flex h-8 items-center justify-center gap-1.5 text-[11px] font-medium hover:bg-[var(--row-hover)] cursor-pointer"
          >
            <RefreshCw className={`h-3 w-3 ${busy ? "animate-spin" : ""}`} />
            Scan USB
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() => setAddingFolder((v) => !v)}
            className="flex h-8 items-center justify-center gap-1.5 border-l border-[var(--line-soft)] text-[11px] font-medium hover:bg-[var(--row-hover)] cursor-pointer"
          >
            <FolderPlus className="h-3 w-3" />
            Add folder
          </button>
        </div>
      </aside>

      <ResizeHandle
        label="Resize devices sidebar"
        direction={1}
        active={devicesPane.isDragging}
        onPointerDown={devicesPane.startResize}
        onNudge={devicesPane.nudge}
        onReset={devicesPane.reset}
      />

      <div className="flex flex-1 flex-col items-center overflow-y-auto bg-[var(--paper)] p-8">
        {selectedDevice ? (
          <DeviceDetailPanel
            device={selectedDevice}
            busy={busy}
            deviceOnlyBooks={deviceOnlyBooks}
            onSync={(d) => void handleSync(d)}
            onRestoreKobo={(d) => void handleRestoreKobo(d)}
            onBackupDb={(d) => void handleBackupDb(d)}
            onRepairDb={(d) => void handleRepairDb(d)}
            onEject={(d) => void handleEject(d)}
            onRemove={(d) => void handleRemoveDevice(d)}
            onScanDeviceOnly={(d) => void handleScanDeviceOnly(d)}
            onImportDeviceBooks={(paths, d) => void handleImportDeviceBooks(paths, d)}
          />
        ) : (
          <WifiSyncPanel
            wifiStatus={wifiStatus}
            portInput={portInput}
            busy={busy}
            onPortChange={setPortInput}
            onToggleWifi={() => void handleToggleWifi()}
            onCopyUrl={(url) => void copyText(url)}
          />
        )}
      </div>
    </div>
  );
}
