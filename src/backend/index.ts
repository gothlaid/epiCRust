import { isTauri } from "@tauri-apps/api/core";
import type { Game, InstallStatus, Preferences, Profile, Settings, Theme } from "../types";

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
  /** Set where installing games is simulated, so its results can be stored. */
  setDemoStatus?(id: string, status: InstallStatus): Promise<void>;
  launchGame(id: string): Promise<void>;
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
