export interface KoboHealthReport {
  integrityOk: boolean;
  integrityMessages: string[];
  pageSize: number;
  sideloadedBooks: number;
  activeShelves: number;
  highlightCount: number;
}

export interface KoboDeviceInfo {
  mountPath: string;
  modelName: string;
  modelId: string;
  screenWidth: number;
  screenHeight: number;
  serial: string;
  firmware: string;
  freeBytes: number;
  totalBytes: number;
  health: KoboHealthReport;
  lastDbBackup: string | null;
}

export type DeviceKind = "kobo" | "kindle" | "pocketbook" | "koreader" | "android" | "folder";

export interface DeviceInfo {
  id: string;
  name: string;
  kind: DeviceKind;
  mountPath: string;
  connected: boolean;
  saved: boolean;
  format: string;
  firmware: string;
  serial: string;
  freeBytes: number;
  totalBytes: number;
  bookCount: number;
  highlightCount: number;
  hasKoreader: boolean;
  koboHealth: KoboHealthReport | null;
}

export interface DeviceOnlyBook {
  title: string;
  path: string;
  fileSize: number;
  format: string;
}

export interface DeviceSyncResult {
  deviceName: string;
  sentBooks: number;
  updatedCollections: number;
  pulledProgress: number;
  backupPath: string | null;
  warnings: string[];
}

export interface SyncResult {
  backupPath: string;
  sentBooks: number;
  updatedCollections: number;
  pulledProgress: number;
  warnings: string[];
}

export interface RestoreResult {
  backupPath: string;
  restoredBooks: number;
  skippedBooks: number;
}

export interface RepairResult {
  backupPath: string;
  integrityOk: boolean;
  pageSize: number;
  preservedUser: boolean;
  message: string;
}

export interface WifiProgressRecord {
  document: string;
  bookTitle: string | null;
  progress: string;
  percentage: number;
  device: string;
  timestamp: number;
}

export interface WifiServerStatus {
  running: boolean;
  port: number;
  lanIp: string;
  webUrl: string;
  opdsUrl: string;
  kosyncUrl: string;
  syncedItems: WifiProgressRecord[];
}

export const DEVICE_KIND_LABELS: Record<DeviceKind, string> = {
  kobo: "Kobo",
  kindle: "Kindle",
  pocketbook: "PocketBook",
  koreader: "KOReader",
  android: "Android",
  folder: "Folder",
};
