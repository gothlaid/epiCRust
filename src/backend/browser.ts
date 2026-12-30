import mockLibrary from "../../src-tauri/src/api/mock_library.json";
import type { Game, InstallStatus, Preferences, Profile, Theme } from "../types";
import type { Backend } from ".";
import { createDemoDownloads } from "./demoDownloads";

// Lets the interface be developed in a normal browser. Validation and storage
// are simplified; the real implementation is in src-tauri.

const PREFIX = "epicrust:";

function read<T>(key: string, fallback: T): T {
  const value = localStorage.getItem(PREFIX + key);
  return value === null ? fallback : (JSON.parse(value) as T);
}

function write(key: string, value: unknown) {
  localStorage.setItem(PREFIX + key, JSON.stringify(value));
}

function pickFile(accept: string): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.oncancel = () => resolve(null);
    input.click();
  });
}

function toDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result as string);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}

const defaultPreferences: Preferences = {
  defaultFilter: "all",
  defaultSort: "title",
  reduceMotion: false,
  customCssEnabled: true,
  glassWindow: false,
  glassTint: 65,
  gamesDir: null,
  syncSaves: true,
};

const demoGames = mockLibrary as (Omit<
  Game,
  "installPath" | "external" | "updateAvailable" | "cloudSaves" | "store" | "dlcs"
> & {
  sizeMb: number;
})[];

const DLC_SIZE_MB = 1200;

const demoDlcs = [
  { id: "dlc-north", title: "Северный архипелаг", installable: true },
  { id: "dlc-storm", title: "Сезон штормов", installable: true },
  { id: "dlc-music", title: "Музыка из игры", installable: false },
];

const inDays = (days: number) => new Date(Date.now() + days * 86_400_000).toISOString();

async function getLibrary() {
  const statuses = read<Record<string, InstallStatus>>("statuses", {});
  return demoGames.map((game): Game => {
    const status = statuses[game.id] ?? game.status;
    return {
      ...game,
      status,
      installPath: status === "installed" ? `D:\\Games\\${game.title}` : null,
      external: false,
      updateAvailable: false,
      cloudSaves: true,
      store: null,
      dlcs:
        game.id === demoGames[0].id
          ? demoDlcs.map((dlc) => ({
              ...dlc,
              status:
                status === "installed" ? (statuses[dlc.id] ?? "not_installed") : "not_installed",
              sizeMb: statuses[dlc.id] === "installed" ? DLC_SIZE_MB : null,
              updateAvailable: false,
            }))
          : [],
    };
  });
}

const baseId = (id: string) => (demoDlcs.some((dlc) => dlc.id === id) ? demoGames[0].id : null);

const sizeMb = (id: string) => demoGames.find((game) => game.id === id)?.sizeMb ?? DLC_SIZE_MB;

export const browserBackend: Backend = {
  getLibrary: async () => (read("account", null) ? getLibrary() : []),
  refreshLibrary: getLibrary,
  getAccount: async () => read<string | null>("account", null),
  requestLoginCode: async () => "demo",
  async openLoginPage() {},
  // Any text signs in to a fictional account.
  async login() {
    write("account", "Demo");
    return "Demo";
  },
  async logout() {
    write("account", null);
  },
  ...createDemoDownloads(sizeMb, baseId, (id, status) =>
    write("statuses", { ...read("statuses", {}), [id]: status }),
  ),
  getGameSize: async (id) => ({ downloadMb: sizeMb(id) * 0.8, diskMb: sizeMb(id) }),
  pickGamesDir: async () => "D:\\Games",
  async launchGame() {
    throw "Игру нельзя запустить из браузера";
  },
  getPlaying: async () => [],
  onPlaying: () => () => {},
  syncSaves: async () => ({ kind: "same" }),
  onSavesSynced: () => () => {},
  getStoreHighlights: async () => ({
    current: demoGames.slice(2, 4).map(({ id, title, cover }) => ({
      ...{ id, title, cover, path: null },
      ...{ start: inDays(-3), end: inDays(4) },
    })),
    upcoming: demoGames.slice(4, 5).map(({ id, title, cover }) => ({
      ...{ id, title, cover, path: null },
      ...{ start: inDays(4), end: inDays(11) },
    })),
  }),
  openStore: async () => void window.open("https://store.epicgames.com/ru/"),
  async getSettings() {
    return {
      preferences: { ...defaultPreferences, ...read("preferences", {}) },
      profile: read<Profile>("profile", { name: "Игрок", avatar: null }),
      theme: read<Theme | null>("theme", null),
      customCss: read("css", ""),
      backgroundsDir: "",
      defaultGamesDir: "C:\\Users\\Demo\\Games",
    };
  },
  async savePreferences(preferences) {
    write("preferences", preferences);
  },
  async saveProfile(profile) {
    write("profile", profile);
  },
  // A browser tab cannot be transparent.
  async setWindowGlass() {},
  async saveTheme(theme) {
    write("theme", theme);
  },
  async saveCustomCss(css) {
    write("css", css);
  },
  async exportTheme(theme) {
    const link = document.createElement("a");
    const blob = new Blob([JSON.stringify(theme, null, 2)], { type: "application/json" });
    link.href = URL.createObjectURL(blob);
    link.download = "epicrust-theme.json";
    link.click();
    URL.revokeObjectURL(link.href);
    return true;
  },
  async importTheme() {
    const file = await pickFile("application/json,.json");
    if (!file) return null;
    const theme = JSON.parse(await file.text()) as Theme;
    if (theme.schemaVersion !== 1 || !theme.colors) throw "Некорректная тема";
    return theme.background.kind === "file" ? { ...theme, background: { kind: "none" } } : theme;
  },
  async pickBackground() {
    const file = await pickFile("image/png,image/jpeg,image/webp,image/gif");
    if (!file) return null;
    write("background", await toDataUrl(file));
    return `bg-${Date.now()}.png`;
  },
  backgroundUrl: () => read("background", ""),
};
