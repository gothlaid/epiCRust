import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Backend } from ".";

export const tauriBackend: Backend = {
  getLibrary: () => invoke("get_library"),
  setInstallStatus: (id, status) => invoke("set_install_status", { id, status }),
  launchGame: (id) => invoke("launch_game", { id }),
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
