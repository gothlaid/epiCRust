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
import type { Download, Game, StorePage } from "../types";
import { errorText, useNotify } from "./notifications";

interface LibraryContextValue {
  /** Epic Games account name; null when signed out, undefined while loading. */
  account: string | null | undefined;
  games: Game[];
  refreshing: boolean;
  /** Rejects if Epic does not accept the code. */
  login(code: string): Promise<void>;
  logout(): Promise<void>;
  refresh(): void;
  downloads: Download[];
  /** Ids of the games that are running. */
  playing: string[];
  /** Installs or updates a game. Problems with any of these are shown to the user. */
  install(id: string): void;
  uninstall(id: string): Promise<void>;
  /** Also looks for new games when the user comes back. */
  openStore(page: StorePage, inBrowser?: boolean): void;
  pause(id: string): void;
  resume(id: string): void;
  /** Also deletes what has been downloaded. */
  cancel(id: string): void;
}

const LibraryContext = createContext<LibraryContextValue | null>(null);

export function useLibrary() {
  const value = use(LibraryContext);
  if (!value) throw new Error("useLibrary must be used inside LibraryProvider");
  return value;
}

/** The game or add-on that is being downloaded. An add-on has the cover of its game. */
export function downloadTarget(games: Game[], { gameId, baseId }: Download) {
  const game = games.find((game) => game.id === (baseId ?? gameId));
  if (!game || !baseId) return game;
  const dlc = game.dlcs.find((dlc) => dlc.id === gameId);
  return dlc && { id: dlc.id, title: `${game.title}: ${dlc.title}`, cover: game.cover };
}

/** Only one game is downloaded at a time. */
export const activeDownload = (downloads: Download[]) =>
  downloads.find((item) => ["preparing", "downloading", "finishing"].includes(item.stage));

export function LibraryProvider({ children }: { children: ReactNode }) {
  const notify = useNotify();
  const [account, setAccount] = useState<string | null>();
  const [games, setGames] = useState<Game[]>([]);
  const [refreshing, setRefreshing] = useState(false);
  const [downloads, setDownloads] = useState<Download[]>([]);
  const [playing, setPlaying] = useState<string[]>([]);
  // Results that arrive after signing out belong to nobody.
  const session = useRef(0);
  const storeReturn = useRef(() => {});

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
    setRefreshing(false);
  }, []);

  useEffect(() => {
    // An event is always newer than the answer to the first request.
    let received = false;
    const stopDownloads = backend.onDownloads((list) => {
      received = true;
      setDownloads(list);
    });
    backend
      .getDownloads()
      .then((list) => {
        if (!received) setDownloads(list);
      })
      .catch((error) => notify(errorText(error)));
    const stopLibrary = backend.onLibraryChange(() => {
      const current = session.current;
      backend
        .getLibrary()
        .then((loaded) => {
          if (current === session.current) setGames(loaded);
        })
        .catch((error) => notify(errorText(error)));
    });
    return () => {
      received = true;
      stopDownloads();
      stopLibrary();
    };
  }, [notify]);

  useEffect(() => {
    let received = false;
    const stop = backend.onPlaying((ids) => {
      received = true;
      setPlaying(ids);
    });
    backend
      .getPlaying()
      .then((ids) => {
        if (!received) setPlaying(ids);
      })
      .catch((error) => notify(errorText(error)));
    return () => {
      received = true;
      stop();
    };
  }, [notify]);

  useEffect(
    () =>
      backend.onSavesSynced(({ gameId, result, error }) => {
        const title = games.find((game) => game.id === gameId)?.title ?? gameId;
        if (error) {
          notify(`Сохранения «${title}» не отправлены в облако. ${error}`);
        } else if (result?.kind === "conflict") {
          notify(
            `Сохранения «${title}» изменились и здесь, и в облаке. Откройте игру в библиотеке и выберите, какие оставить.`,
          );
        }
      }),
    [notify, games],
  );

  const actions = useMemo(() => {
    const report = (action: Promise<void>) => action.catch((error) => notify(errorText(error)));
    return {
      install: (id: string) => void report(backend.installGame(id)),
      uninstall: (id: string) => report(backend.uninstallGame(id)),
      pause: (id: string) => void report(backend.pauseDownload(id)),
      resume: (id: string) => void report(backend.resumeDownload(id)),
      cancel: (id: string) => void report(backend.cancelDownload(id)),
      openStore: (page: StorePage, inBrowser = false) => {
        const back = () => void refresh();
        // Adding the same listener twice would still refresh twice.
        window.removeEventListener("focus", storeReturn.current);
        storeReturn.current = back;
        window.addEventListener("focus", back, { once: true });
        void report(backend.openStore(page, inBrowser));
      },
    };
  }, [notify, refresh]);

  const value = useMemo<LibraryContextValue>(
    () => ({
      account,
      games,
      refreshing,
      login,
      logout,
      refresh: () => void refresh(),
      downloads,
      playing,
      ...actions,
    }),
    [account, games, refreshing, login, logout, refresh, downloads, playing, actions],
  );

  return <LibraryContext value={value}>{children}</LibraryContext>;
}
