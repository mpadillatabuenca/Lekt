import { invoke } from "@tauri-apps/api/core";
import { CommandError, extractErrorMessage, type BackendErrorPayload } from "./errors";

export { CommandError, extractErrorMessage, type BackendErrorPayload };

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    if (typeof err === "object" && err !== null && "code" in err && "message" in err) {
      const payload = err as BackendErrorPayload;
      throw new CommandError(payload.code, payload.message);
    }
    throw new CommandError("UNKNOWN", extractErrorMessage(err));
  }
}
