import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type EventCallback } from "@tauri-apps/api/event";
import type { AfterGame, Download, StoreProgress } from "../types";
import type { Backend } from ".";

function subscribe<T>(event: string, callback: EventCallback<T>) {
  const stop = listen(event, callback);
  return () => void stop.then((unlisten) => unlisten());
}

export const tauriBackend: Backend = {
  getLibrary: () => invoke("get_library"),
  refreshLibrary: () => invoke("refresh_library"),
  getAccount: () => invoke("get_account"),
  requestLoginCode: () => invoke("request_login_code"),
  openLoginPage: () => invoke("open_login_page"),
  login: (code) => invoke("login", { code }),
  logout: () => invoke("logout"),
  launchGame: (id) => invoke("launch_game", { id }),
  getDownloads: () => invoke("get_downloads"),
  onDownloads: (listener) => subscribe<Download[]>("downloads", (event) => listener(event.payload)),
  onLibraryChange: (listener) => subscribe("library", listener),
  getGameSize: (id) => invoke("get_game_size", { id }),
  installGame: (id) => invoke("install_game", { id }),
  pauseDownload: (id) => invoke("pause_download", { id }),
  resumeDownload: (id) => invoke("resume_download", { id }),
  cancelDownload: (id) => invoke("cancel_download", { id }),
  uninstallGame: (id) => invoke("uninstall_game", { id }),
  pickGamesDir: () => invoke("pick_games_dir"),
  openInPartner: (id) => invoke("open_in_partner", { id }),
  openPartnerPage: (id) => invoke("open_partner_page", { id }),
  activateUbisoft: () => invoke("activate_ubisoft"),
  getPlaying: () => invoke("get_playing"),
  onPlaying: (listener) => subscribe<string[]>("playing", (event) => listener(event.payload)),
  syncSaves: (id, keep) => invoke("sync_saves", { id, keep }),
  onSavesSynced: (listener) => subscribe<AfterGame>("saves", (event) => listener(event.payload)),
  showStore: (bounds) => invoke("show_store", { bounds }),
  hideStore: () => invoke("hide_store"),
  openStore: (page, inBrowser) => invoke("open_store", { page, inBrowser }),
  controlStore: (action) => invoke("control_store", { action }),
  onStoreProgress: (listener) =>
    subscribe<StoreProgress>("store", (event) => listener(event.payload)),
  getSettings: () => invoke("get_settings"),
  savePreferences: (preferences) => invoke("save_preferences", { preferences }),
  saveProfile: (profile) => invoke("save_profile", { profile }),
  setWindowGlass: (enabled) => invoke("set_window_glass", { enabled }),
  saveTheme: (theme) => invoke("save_theme", { theme }),
  saveCustomCss: (css) => invoke("save_custom_css", { css }),
  exportTheme: (theme) => invoke("export_theme", { theme }),
  importTheme: () => invoke("import_theme"),
  pickBackground: () => invoke("pick_background"),
  backgroundUrl: (dir, file) => {
    const separator = dir.includes("\\") ? "\\" : "/";
    return convertFileSrc(`${dir}${separator}${file}`);
  },
};
