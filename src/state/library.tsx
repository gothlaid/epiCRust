import {
  createContext,
  use,
  useCallback,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { backend } from "../backend";
import type { Game, InstallStatus } from "../types";
import { errorText, useNotify } from "./notifications";

export interface Download {
  gameId: string;
  /** 0 to 1. */
  progress: number;
  paused: boolean;
}

interface LibraryContextValue {
  /** null while loading. */
  games: Game[] | null;
  /** The first download that is not paused is the active one. */
  downloads: Download[];
  install(id: string): void;
  uninstall(id: string): void;
  togglePause(id: string): void;
  cancel(id: string): void;
}

const LibraryContext = createContext<LibraryContextValue | null>(null);

export function useLibrary() {
  const value = use(LibraryContext);
  if (!value) throw new Error("useLibrary must be used inside LibraryProvider");
  return value;
}

export const activeDownload = (downloads: Download[]) => downloads.find((item) => !item.paused);

// Downloads are simulated until the Epic Games client exists.
const TICK_MS = 500;
const MOCK_DURATION_MS = 60_000;
const INITIAL_DOWNLOAD: Download = { gameId: "neon-ferry", progress: 0.37, paused: false };

export function LibraryProvider({ children }: { children: ReactNode }) {
  const notify = useNotify();
  const [games, setGames] = useState<Game[] | null>(null);
  const [downloads, setDownloads] = useState<Download[]>([]);

  useEffect(() => {
    let current = true;
    backend
      .getLibrary()
      .then((loaded) => {
        if (!current) return;
        setGames(loaded);
        const game = loaded.find((item) => item.id === INITIAL_DOWNLOAD.gameId);
        if (game?.status === "not_installed") setDownloads([INITIAL_DOWNLOAD]);
      })
      .catch((error) => {
        if (!current) return;
        setGames([]);
        notify(`Не удалось загрузить библиотеку: ${errorText(error)}`);
      });
    return () => {
      current = false;
    };
  }, [notify]);

  const setStatus = useCallback(
    async (id: string, status: InstallStatus) => {
      try {
        await backend.setInstallStatus(id, status);
        setGames(
          (list) => list && list.map((game) => (game.id === id ? { ...game, status } : game)),
        );
      } catch (error) {
        notify(errorText(error));
      }
    },
    [notify],
  );

  const activeId = activeDownload(downloads)?.gameId;
  useEffect(() => {
    if (!activeId) return;
    const timer = setInterval(() => {
      setDownloads((list) =>
        list.map((item) =>
          item.gameId === activeId
            ? { ...item, progress: Math.min(1, item.progress + TICK_MS / MOCK_DURATION_MS) }
            : item,
        ),
      );
    }, TICK_MS);
    return () => clearInterval(timer);
  }, [activeId]);

  const finishedId = downloads.find((item) => item.progress >= 1)?.gameId;
  useEffect(() => {
    if (!finishedId) return;
    void setStatus(finishedId, "installed").then(() =>
      setDownloads((list) => list.filter((item) => item.gameId !== finishedId)),
    );
  }, [finishedId, setStatus]);

  const value = useMemo<LibraryContextValue>(
    () => ({
      games,
      downloads,
      install: (id) =>
        setDownloads((list) =>
          list.some((item) => item.gameId === id)
            ? list
            : [...list, { gameId: id, progress: 0, paused: false }],
        ),
      uninstall: (id) => void setStatus(id, "not_installed"),
      togglePause: (id) =>
        setDownloads((list) =>
          list.map((item) => (item.gameId === id ? { ...item, paused: !item.paused } : item)),
        ),
      cancel: (id) => setDownloads((list) => list.filter((item) => item.gameId !== id)),
    }),
    [games, downloads, setStatus],
  );

  return <LibraryContext value={value}>{children}</LibraryContext>;
}
