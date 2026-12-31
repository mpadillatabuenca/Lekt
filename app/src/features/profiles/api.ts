import { invokeCommand } from "../../shared/lib/tauri";
import type { LibraryResponse } from "../library/types";
import type { ProfilesResponse } from "./types";

export const profilesApi = {
  listProfiles: () => invokeCommand<ProfilesResponse>("list_profiles"),
  createProfile: (name: string) => invokeCommand<ProfilesResponse>("create_profile", { name }),
  switchProfile: (name: string) => invokeCommand<LibraryResponse>("switch_profile", { name }),
};
