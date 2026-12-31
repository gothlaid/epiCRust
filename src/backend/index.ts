import { isTauri } from "@tauri-apps/api/core";
import type {
  Activation,
  Bounds,
  SaveSide,
  SyncResult,
  AfterGame,
  Download,
  Game,
  GameSize,
  Preferences,
  Profile,
  Settings,
  StoreAction,
  StorePage,
  StoreProgress,
  Theme,
} from "../types";

export interface Backend {
  /** Name of the signed-in Epic Games account. */
  getAccount(): Promise<string | null>;
  /** Lets the user sign in in a window; resolves to null if they close it. */
  requestLoginCode(): Promise<string | null>;
  /** Opens Epic's sign-in page in the user's browser. */
  openLoginPage(): Promise<void>;
  /** Takes the code or the whole page that shows it; resolves to the name. */
  login(code: string): Promise<string>;
  logout(): Promise<void>;
  /** Games from the last refresh, available at once and offline. */
  getLibrary(): Promise<Game[]>;
  /** Asks Epic for the current list, which may take a minute. */
  refreshLibrary(): Promise<Game[]>;
  getDownloads(): Promise<Download[]>;
  /** Called with the whole list on every change. Returns a way to stop. */
  onDownloads(listener: (downloads: Download[]) => void): () => void;
  /** Called after a game was installed, updated or removed. */
  onLibraryChange(listener: () => void): () => void;
  /** Asks Epic, which takes a few seconds. */
  getGameSize(id: string): Promise<GameSize>;
  /** Adds the game to the queue. Also updates an installed one. */
  installGame(id: string): Promise<void>;
  pauseDownload(id: string): Promise<void>;
  resumeDownload(id: string): Promise<void>;
  /** Also deletes what has been downloaded. */
  cancelDownload(id: string): Promise<void>;
  uninstallGame(id: string): Promise<void>;
  /** Resolves to null if the user closed the dialog. */
  pickGamesDir(): Promise<string | null>;
  /** Resolves once the game has started. */
  launchGame(id: string): Promise<void>;
  /** Hands the game over to EA App or Ubisoft Connect; false if that is not installed. */
  openInPartner(id: string): Promise<boolean>;
  /** Opens the official download page of that launcher in the browser. */
  openPartnerPage(id: string): Promise<void>;
  /** Adds all Ubisoft games to the linked Ubisoft account. */
  activateUbisoft(): Promise<Activation>;
  /** Ids of the games that are running. */
  getPlaying(): Promise<string[]>;
  onPlaying(listener: (ids: string[]) => void): () => void;
  /** Without `keep` a conflict is only reported and nothing changes. */
  syncSaves(id: string, keep: SaveSide | null): Promise<SyncResult>;
  onSavesSynced(listener: (synced: AfterGame) => void): () => void;
  /**
   * Lays Epic's store over the interface at this place, or moves it there.
   * The first time takes a few seconds, as it signs the user in.
   */
  showStore(bounds: Bounds): Promise<void>;
  hideStore(): Promise<void>;
  openStore(page: StorePage, inBrowser: boolean): Promise<void>;
  controlStore(action: StoreAction): Promise<void>;
  onStoreProgress(listener: (progress: StoreProgress) => void): () => void;
  getSettings(): Promise<Settings>;
  savePreferences(preferences: Preferences): Promise<void>;
  saveProfile(profile: Profile): Promise<void>;
  /** Turns the system blur behind the window on or off. */
  setWindowGlass(enabled: boolean): Promise<void>;
  saveTheme(theme: Theme): Promise<void>;
  saveCustomCss(css: string): Promise<void>;
  /** Resolves to false if the user closed the dialog. */
  exportTheme(theme: Theme): Promise<boolean>;
  /** Resolves to null if the user closed the dialog. */
  importTheme(): Promise<Theme | null>;
  /** Resolves to a stored file name, or null if the user closed the dialog. */
  pickBackground(): Promise<string | null>;
  /** Address the web view can load a stored background from. */
  backgroundUrl(backgroundsDir: string, file: string): string;
}

/** Outside Tauri (`npm run dev` in a browser) a localStorage stand-in is used. */
export const backend: Backend = isTauri()
  ? (await import("./tauri")).tauriBackend
  : (await import("./browser")).browserBackend;
