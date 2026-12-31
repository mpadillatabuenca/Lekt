import { invokeCommand } from "../../shared/lib/tauri";
import type { ImportResult } from "../../shared/types/common";
import type {
  DeviceInfo,
  DeviceKind,
  DeviceOnlyBook,
  DeviceSyncResult,
  KoboDeviceInfo,
  KoboHealthReport,
  RepairResult,
  RestoreResult,
  SyncResult,
  WifiServerStatus,
} from "./types";

export const devicesApi = {
  detectKobo: () => invokeCommand<KoboDeviceInfo | null>("detect_kobo"),
  checkKoboHealth: (mountPath: string) =>
    invokeCommand<KoboHealthReport>("check_kobo_health", { mountPath }),
  backupKoboDb: (mountPath: string) => invokeCommand<string>("backup_kobo_db", { mountPath }),
  repairKoboDb: (mountPath: string) => invokeCommand<RepairResult>("repair_kobo_db", { mountPath }),
  sendBookToKobo: (mountPath: string, bookId: string) =>
    invokeCommand<string>("send_book_to_kobo", { mountPath, bookId }),
  syncKobo: (mountPath: string) => invokeCommand<SyncResult>("sync_kobo", { mountPath }),
  restoreProgressToKobo: (mountPath: string) =>
    invokeCommand<RestoreResult>("restore_progress_to_kobo", { mountPath }),

  detectDevices: () => invokeCommand<DeviceInfo[]>("detect_devices"),
  addSavedDevice: (name: string, kind: DeviceKind, path: string) =>
    invokeCommand<DeviceInfo[]>("add_saved_device", { name, kind, path }),
  removeSavedDevice: (id: string) => invokeCommand<DeviceInfo[]>("remove_saved_device", { id }),
  ejectDevice: (mountPath: string) => invokeCommand<void>("eject_device", { mountPath }),
  scanDeviceOnlyBooks: (kind: DeviceKind, mountPath: string) =>
    invokeCommand<DeviceOnlyBook[]>("scan_device_only_books", { kind, mountPath }),
  importBooksFromDevice: (paths: string[]) =>
    invokeCommand<ImportResult>("import_books_from_device", { paths }),
  syncDevice: (deviceId: string, kind: DeviceKind, mountPath: string) =>
    invokeCommand<DeviceSyncResult>("sync_device", { deviceId, kind, mountPath }),
  sendBookToDevice: (kind: DeviceKind, mountPath: string, bookId: string) =>
    invokeCommand<string>("send_book_to_device", { kind, mountPath, bookId }),

  startWifiServer: (port: number) => invokeCommand<WifiServerStatus>("start_wifi_server", { port }),
  stopWifiServer: () => invokeCommand<WifiServerStatus>("stop_wifi_server"),
  getWifiServerStatus: () => invokeCommand<WifiServerStatus>("get_wifi_server_status"),
};
