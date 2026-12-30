import type { Download, InstallStatus } from "../types";

// Simulates the queue in src-tauri/src/downloads.rs for the browser version.

const TICK_MS = 500;
const DURATION_MS = 60_000;

export function createDemoDownloads(
  sizeMb: (id: string) => number,
  baseId: (id: string) => string | null,
  setStatus: (id: string, status: InstallStatus) => void,
) {
  let items: Download[] = [];
  let timer: ReturnType<typeof setInterval> | undefined;
  const downloadListeners = new Set<(downloads: Download[]) => void>();
  const libraryListeners = new Set<() => void>();

  const update = (next: Download[]) => {
    const activeId = next.find((item) => ["queued", "downloading"].includes(item.stage))?.gameId;
    items = next.map((item) => {
      if (item.stage !== "queued" && item.stage !== "downloading") return item;
      if (item.gameId !== activeId) return { ...item, stage: "queued", speedMb: null };
      const total = item.totalMb ?? 0;
      return {
        ...item,
        stage: "downloading",
        speedMb: total / (DURATION_MS / 1000),
        etaSeconds: ((1 - item.progress) * DURATION_MS) / 1000,
      };
    });
    clearInterval(timer);
    if (activeId) timer = setInterval(tick, TICK_MS);
    downloadListeners.forEach((listener) => listener(items));
  };

  const tick = () => {
    const next = items.map((item) =>
      item.stage === "downloading"
        ? { ...item, progress: item.progress + TICK_MS / DURATION_MS }
        : item,
    );
    const finished = next.filter((item) => item.progress >= 1);
    update(next.filter((item) => item.progress < 1));
    finished.forEach((item) => change(item.gameId, "installed"));
  };

  const change = (id: string, status: InstallStatus) => {
    setStatus(id, status);
    libraryListeners.forEach((listener) => listener());
  };

  const setStage = (id: string, stage: Download["stage"]) =>
    update(
      items.map((item) =>
        item.gameId === id ? { ...item, stage, speedMb: null, etaSeconds: null } : item,
      ),
    );

  return {
    getDownloads: async () => items,
    onDownloads(listener: (downloads: Download[]) => void) {
      downloadListeners.add(listener);
      return () => void downloadListeners.delete(listener);
    },
    onLibraryChange(listener: () => void) {
      libraryListeners.add(listener);
      return () => void libraryListeners.delete(listener);
    },
    async installGame(id: string) {
      if (items.some((item) => item.gameId === id)) return;
      const download: Download = {
        gameId: id,
        baseId: baseId(id),
        stage: "queued",
        update: false,
        progress: 0,
        totalMb: sizeMb(id),
        speedMb: null,
        etaSeconds: null,
        error: null,
      };
      update([...items, download]);
    },
    pauseDownload: async (id: string) => setStage(id, "paused"),
    resumeDownload: async (id: string) => setStage(id, "queued"),
    cancelDownload: async (id: string) => update(items.filter((item) => item.gameId !== id)),
    uninstallGame: async (id: string) => change(id, "not_installed"),
  };
}
