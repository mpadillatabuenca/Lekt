import { invokeCommand } from "../../shared/lib/tauri";
import type { DeviceKind } from "../devices/types";
import type { ExportResult, HighlightItem } from "./types";

export const highlightsApi = {
  getDeviceHighlights: (kind: DeviceKind, mountPath: string) =>
    invokeCommand<HighlightItem[]>("get_device_highlights", { kind, mountPath }),
  getKoboHighlights: (mountPath: string) =>
    invokeCommand<HighlightItem[]>("get_kobo_highlights", { mountPath }),
  parseKindleClippings: (clippingsPath: string) =>
    invokeCommand<HighlightItem[]>("parse_kindle_clippings", { clippingsPath }),
  exportHighlightsListMarkdown: (items: HighlightItem[], outputDir: string) =>
    invokeCommand<ExportResult>("export_highlights_list_markdown", { items, outputDir }),
  exportHighlightsMarkdown: (mountPath: string, outputDir: string) =>
    invokeCommand<ExportResult>("export_highlights_markdown", { mountPath, outputDir }),
};
