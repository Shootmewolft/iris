export const REPOSITORY_URL = "https://github.com/Shootmewolft/iris";
export const AUTHOR_URL = "https://github.com/Shootmewolft";
export const AUTHOR_NAME = "Alvaro Pedrozo";
export const AUTHOR_INITIALS = "AP";
export const LATEST_RELEASE_URL = `${REPOSITORY_URL}/releases/latest`;
export const RELEASES_URL = `${REPOSITORY_URL}/releases`;
export const LICENSE_URL = `${REPOSITORY_URL}/blob/main/LICENSE`;
export const NEW_ISSUE_URL = `${REPOSITORY_URL}/issues/new`;

export const FLAME_COLOR = {
  ACCENT: "#5B3FD9",
  NIGHT: "#9B87FF",
} as const;

export const SURFACE_COLOR = {
  PAPER: "#F7F6F3",
  WHITE: "#FFFFFF",
  NIGHT: "#1A1A1A",
} as const;

export const PLATFORM = {
  WINDOWS: "windows",
  MACOS: "macos",
  LINUX: "linux",
} as const;

export type Platform = (typeof PLATFORM)[keyof typeof PLATFORM];
