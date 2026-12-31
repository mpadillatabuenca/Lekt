import { invokeCommand } from "../../shared/lib/tauri";

export const systemApi = {
  pickFiles: (title: string, filterName: string, extensions: string[], multiple = false) =>
    invokeCommand<string[]>("pick_files", { title, filterName, extensions, multiple }),
  pickFolder: (title: string, defaultDir?: string) =>
    invokeCommand<string | null>("pick_folder", { title, defaultDir: defaultDir ?? null }),
  openFolder: (path: string) => invokeCommand<void>("open_folder", { path }),
};
