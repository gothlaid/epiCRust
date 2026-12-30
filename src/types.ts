// Mirrors the serde types in src-tauri/src.

export type InstallStatus = "installed" | "not_installed";

export interface Game {
  id: string;
  title: string;
  developer: string;
  genres: string[];
  sizeMb: number;
  playtimeMinutes: number;
  status: InstallStatus;
  cover: string;
  description: string;
}

export interface ThemeColors {
  bgBase: string;
  bgSurface: string;
  bgElevated: string;
  textPrimary: string;
  textMuted: string;
  accent: string;
  accentHover: string;
  borderColor: string;
}

export type Background =
  | { kind: "none" }
  | { kind: "url"; url: string }
  | { kind: "file"; file: string };

export interface Theme {
  schemaVersion: 1;
  id: string;
  name: string;
  colors: ThemeColors;
  gradient: string[];
  background: Background;
  cardOpacity: number;
  bgBlur: number;
  radius: number;
}

export type LibraryFilter = "all" | "installed";
export type LibrarySort = "title" | "playtime";

export interface Preferences {
  defaultFilter: LibraryFilter;
  defaultSort: LibrarySort;
  reduceMotion: boolean;
  customCssEnabled: boolean;
}

export interface Settings {
  preferences: Preferences;
  /** null until the user changes the theme. */
  theme: Theme | null;
  customCss: string;
  backgroundsDir: string;
}
