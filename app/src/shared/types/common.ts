export interface ImportResult {
  imported: number;
  skipped: number;
  errors: string[];
}

export interface Toast {
  level: "info" | "ok" | "warn" | "err";
  message: string;
}

export type NavTab = "library" | "devices" | "highlights" | "backup";
