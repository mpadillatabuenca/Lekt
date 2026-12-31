export interface ProfileInfo {
  name: string;
  bookCount: number;
  isActive: boolean;
}

export interface ProfilesResponse {
  activeProfile: string;
  profiles: ProfileInfo[];
}
