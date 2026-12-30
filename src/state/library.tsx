import {
  createContext,
  use,
  useCallback,
  useEffect,
  useMemo,
  useRef,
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
  /** Epic Games account name; null when signed out, undefined while loading. */
  account: string | null | undefined;
  games: Game[];
  refreshing: boolean;
  /** Rejects if Epic does not accept the code. */
  login(code: string): Promise<void>;
  logout(): Promise<void>;
  refresh(): void;
  /** The first download that is not paused is the active one. */
  downloads: Download[];
  /** Missing where games cannot be installed yet. */
  install?(id: string): void;
  uninstall?(id: string): void;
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

// Downloads are only simulated, and only in the browser version.
const TICK_MS = 500;
const MOCK_DURATION_MS = 60_000;
const INITIAL_DOWNLOAD: Download = { gameId: "neon-ferry", progress: 0.37, paused: false };

export function LibraryProvider({ children }: { children: ReactNode }) {
  const notify = useNotify();
  const [account, setAccount] = useState<string | null>();
  const [games, setGames] = useState<Game[]>([]);
  const [refreshing, setRefreshing] = useState(false);
  const [downloads, setDownloads] = useState<Download[]>([]);
  // Results that arrive after signing out belong to nobody.
  const session = useRef(0);

  const refresh = useCallback(async () => {
    const current = session.current;
    setRefreshing(true);
    try {
      const loaded = await backend.refreshLibrary();
      if (current === session.current) setGames(loaded);
    } catch (error) {
      if (current === session.current) {
        notify(`Не удалось обновить библиотеку. ${errorText(error)}`);
      }
    } finally {
      if (current === session.current) setRefreshing(false);
    }
  }, [notify]);

  useEffect(() => {
    let mounted = true;
    Promise.all([backend.getAccount(), backend.getLibrary()])
      .then(([name, cached]) => {
        if (!mounted) return;
        setAccount(name);
        if (!name) return;
        setGames(cached);
        void refresh();
        const demo = cached.find((game) => game.id === INITIAL_DOWNLOAD.gameId);
        if (backend.setDemoStatus && demo?.status === "not_installed") {
          setDownloads([INITIAL_DOWNLOAD]);
        }
      })
      .catch((error) => {
        if (!mounted) return;
        setAccount(null);
        notify(`Не удалось загрузить библиотеку. ${errorText(error)}`);
      });
    return () => {
      mounted = false;
    };
  }, [notify, refresh]);

  const login = useCallback(
    async (code: string) => {
      setAccount(await backend.login(code));
      void refresh();
    },
    [refresh],
  );

  const logout = useCallback(async () => {
    await backend.logout();
    session.current += 1;
    setAccount(null);
    setGames([]);
    setDownloads([]);
    setRefreshing(false);
  }, []);

  const setStatus = useCallback(
    async (id: string, status: InstallStatus) => {
      try {
        await backend.setDemoStatus?.(id, status);
        setGames((list) => list.map((game) => (game.id === id ? { ...game, status } : game)));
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
      account,
      games,
      refreshing,
      login,
      logout,
      refresh: () => void refresh(),
      downloads,
      install:
        backend.setDemoStatus &&
        ((id) =>
          setDownloads((list) =>
            list.some((item) => item.gameId === id)
              ? list
              : [...list, { gameId: id, progress: 0, paused: false }],
          )),
      uninstall: backend.setDemoStatus && ((id) => void setStatus(id, "not_installed")),
      togglePause: (id) =>
        setDownloads((list) =>
          list.map((item) => (item.gameId === id ? { ...item, paused: !item.paused } : item)),
        ),
      cancel: (id) => setDownloads((list) => list.filter((item) => item.gameId !== id)),
    }),
    [account, games, refreshing, login, logout, refresh, downloads, setStatus],
  );

  return <LibraryContext value={value}>{children}</LibraryContext>;
}
