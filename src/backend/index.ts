import { isTauri } from "@tauri-apps/api/core";
import type { Game, InstallStatus, Preferences, Profile, Settings, Theme } from "../types";

export interface Backend {
  getLibrary(): Promise<Game[]>;
  setInstallStatus(id: string, status: InstallStatus): Promise<void>;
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
