// Mirrors the serde types in src-tauri/src.

export type InstallStatus = "installed" | "not_installed";

export interface Game {
  id: string;
  title: string;
  developer: string;
  genres: string[];
  /** null if unknown: Epic reports it only for installed games. */
  sizeMb: number | null;
  playtimeMinutes: number | null;
  status: InstallStatus;
  installPath: string | null;
  /** Installed by the official launcher, which has to update and remove it. */
  external: boolean;
  updateAvailable: boolean;
  /** Epic keeps the saves of this game. */
  cloudSaves: boolean;
  /** The launcher of another company that installs the game instead. */
  store: string | null;
  cover: string | null;
  description: string;
  /** Add-ons owned by the account. */
  dlcs: Dlc[];
}

export interface Dlc {
  id: string;
  title: string;
  /** Otherwise it is a part of the game and there is nothing to download. */
  installable: boolean;
  status: InstallStatus;
  sizeMb: number | null;
  updateAvailable: boolean;
}

/** A page of Epic's website. */
export type StorePage =
  | { kind: "home" | "giveaways" | "sale" | "new" | "free_to_play" }
  | { kind: "search"; text: string };

export type StoreAction = "back" | "forward" | "reload";

export interface StoreProgress {
  /** Whose page is open. */
  host: string;
  loading: boolean;
}

/** Place inside the window, in CSS pixels. */
export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface GameSize {
  downloadMb: number;
  diskMb: number;
}

export type SaveSide = "local" | "cloud";

export type SyncResult =
  | { kind: "empty" | "same" | "downloaded" | "uploaded" }
  /** Both sides have changed. Times are in seconds since 1970. */
  | { kind: "conflict"; localTime: number; cloudTime: number };

/** How syncing the saves went after a game was closed. */
export interface AfterGame {
  gameId: string;
  result: SyncResult | null;
  error: string | null;
}

export type DownloadStage =
  "queued" | "preparing" | "downloading" | "finishing" | "paused" | "failed";

export interface Download {
  /** Id of a game or an add-on. */
  gameId: string;
  /** For an add-on, the game it belongs to. */
  baseId: string | null;
  stage: DownloadStage;
  update: boolean;
  /** 0 to 1. */
  progress: number;
  totalMb: number | null;
  /** Per second. */
  speedMb: number | null;
  etaSeconds: number | null;
  error: string | null;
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
  { kind: "none" } | { kind: "url"; url: string } | { kind: "file"; file: string };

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

export type Language = "ru" | "en";

export interface Preferences {
  language: Language;
  defaultFilter: LibraryFilter;
  defaultSort: LibrarySort;
  reduceMotion: boolean;
  customCssEnabled: boolean;
  glassWindow: boolean;
  /** 0 to 100. */
  glassTint: number;
  /** null for the default folder. */
  gamesDir: string | null;
  syncSaves: boolean;
}

export interface Profile {
  name: string;
  /** PNG data URL. */
  avatar: string | null;
}

export interface Settings {
  preferences: Preferences;
  profile: Profile;
  /** null until the user changes the theme. */
  theme: Theme | null;
  customCss: string;
  backgroundsDir: string;
  defaultGamesDir: string;
}

/** Launchers that can be opened from here; the names match `Game.store`. */
export const partners = ["EA App", "Ubisoft Connect"] as const;
export type Partner = (typeof partners)[number];

/** `nothing` means that all games were active, `needs_link` that the accounts are not linked. */
export type Activation = "done" | "nothing" | "needs_link";
